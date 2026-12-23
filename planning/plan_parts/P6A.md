## 35. Postures, closures, pins, one `Cx`

### 35.1 What it owns and decisions served

The substrate owns the build graph, runtime admission, execution budgets and process supervision. During a
campaign or shift replay the dispatcher needs the disposition of a proposed load when a worker times out.
The gym operator needs the same answer after interruption and retry, including which root is authoritative.
At close, the controller needs to know whether a reviewed intent reached FA before the acknowledgment was lost.
These paths share supervision and recovery, while material balances, time in the scenario and bookkeeping rules
stay with the domain owners (§§9, 13, 20, 25, 32–33, 39).

**FACT (`CheckedAtPinnedSource` / `ReportedInCompanion`).** At the audited pins, `fsqlite` 0.5.1 resolves a `^0.6.2`
runtime requirement, `fastmcp-rust` 0.14.0 requires `=0.6.2`, and FA at `455fd0fd5f3a4b512f54685e96249924362e4385`
pins 0.5.0. Main targets `=0.7.0` (E404, E519–E520, E526, ADJ-P-2/3). FrankenSim
`1db0c116997d5a8fcbd06483c1ecb48b9de44578` and FA `455fd0fd5f3a4b512f54685e96249924362e4385` exist as local commits
not yet on a remote branch (`OPEN-PROG-3`, ADJ-E1-38). Mining has zero `asupersync::` Rust use sites in its
`fmine-*` crates. Its `fsqlite` dependency explains why a runtime can appear in a lockfile without supervising an
ordinary command (E531, E533–E535, P00-BASELINE). A package graph, a working normal-route witness and a durability
witness each answer a distinct admission question.

### 35.2 Verdicts on method

| Candidate | Verdict | Role |
|---|---|---|
| Single graph and transitive runtime | KILL (H-B1-A, X1) | Check tooling and negative use-site control |
| One graph for suite and numerics | KILL (H-B1-B, X1, ADJ-P-1/2/3) | Data, Worker and Oracle contracts |
| Local typed pack and bounded compiled inputs | RESURRECT (H-B1-C, ADJ-X1-1) | Early analog and fallback (§37) |
| Closure-specific contracts | AMEND (H-B1-D, ADJ-X1-3/4, ADJ-P-2/3) | Build and runtime witnesses |
| General-purpose libraries | KILL (H-B1-E, X1) | External references and bounded fallback |

### 35.3 Decisions

- **ADR-SUB-01. Assign a posture to each admitted use.** A foundation can have different postures for distinct
  consumers. Keep one stack row per admitted use. *Why:* a linked dependency, copied leaf, source card and worker
  receipt each need a different upgrade test and failure disposition.
- **ADR-SUB-02. Resolve closures independently, on demand.** Give each activated workspace its own lock and
  toolchain selection. Compile shared `fquarry-wire` from the same local source. Explicitly exclude the other
  workspaces from main. New transitive edges must earn admission before changing the effective feature union.
  *Why:* sibling pins require incompatible `asupersync` versions (`0.5.0`, `0.6.2`, `0.7.0`) and nightly features,
  so a single workspace would force duplicate runtimes or nightly toolchains into `main`.
- **ADR-RT-01. Keep the context in the supervisor.** `fquarry-runtime` owns `asupersync::Cx`, region lifetime,
  cancellation and worker reaping. Domain inputs carry registered `AggTime` and `KernelCtl` with pinned Philox
  key/counter mapping and stable scenario opportunities and draw slots for shared innovations (§13.4).
  The driver checks cancellation at bounded steps and the writer resolves occurrence status at interruption.
  A host deadline can stop execution and record an outcome. Sim event time follows the domain clock (§§9, 13, 32).
  *Why:* confining `Cx` to the supervisor keeps domain crates pure, deterministic under `LabRuntime`, offline
  verifiable and portable to the `KILL-SUB-RUNTIME` std fallback without rewriting domain logic.
- **ADR-SUB-03. Target stable and keep reference tools in their lane.** Stable slim+process on both native targets
  is a gate. A recorded M0 fallback pins `nightly-2026-08-31` for the same feature set. A nightly-only dependency
  seeking admission to main needs its own ADR and pin. An upstream repository toolchain file is source
  evidence (ADJ-P-2). Local statistical and optimization kernels require independently checked answers. *Why:*
  `fsci-stats`/`spatial`/`linalg` require `portable_simd` unconditionally whereas `asupersync` `slim-runtime-profile`
  does not, so isolating oracles keeps `main` reproducible on stable Rust.

### 35.4 Types, pins and interfaces

**DESIGN.** Postures govern the artifact that crosses the boundary.

| Posture | Admission evidence | Result used by FrankenAggregates |
|---|---|---|
| Consume | Exact release, normal route, feature and behavior checks | Linked API within one closure |
| Lift | Pinned source closure, rights, upstream and local digests, parity | Reviewed local source |
| Data | Snapshot, schema, selectors, provenance and use rights | Immutable data or compiled format |
| Worker | Pinned binary, typed protocol, actor and bounded process lifecycle | Scoped result or receipt |
| Oracle | Pinned independent reference, inputs, tolerances and trace | Runner result or qualified artifact |
| Pattern | Source locator and local fixture or decision | Architecture or test precedent |

| Closure | Activation and rule | Runtime and consumer |
|---|---|---|
| `main` | M0 stable target, one resolved runtime package ID per target | `asupersync =0.7.0`, `fquarry-runtime` |
| `ingest` | M0 mirror and rebuildable staging (§38) | `fsqlite =0.5.1` when used, isolated 0.6-family runtime |
| `mcp` | M2 admitted projection, own lifetime (§34) | `fastmcp-rust =0.14.0`, runtime `=0.6.2` |
| `oracle` | M0 dev/verification-runner reference runs on demand | HiGHS, NetworkX, SciPy, `fsci-* =0.5.1`, PROJ/GDAL/PDAL |

`fa --json` is a Worker under §39. The pinned FrankenSim `xtask matdb-pack` runs as an Oracle on the verification
runner (`rch` workers; `dsr` for releases; no GitHub Actions workflows, ADR-VERIFY-08, ADJ-E1-48; §37). Neither is
part of any FrankenAggregates Cargo closure. Local model workers for `InferencePolicyArtifact` confirmation (§32,
FP-6, ADJ-E1-44) also run strictly as bounded Workers under the same inference broker protocol without a remote
network endpoint. Transport isolation for MCP survives a future compatible runtime pin. A future fsqlite release
needs a new resolved graph and admission record. Projections remain in ingest under ADJ-P-3. Ingest and MCP
maintain the toolchain selected by their own verified release graphs.

| Foundation or reference | Posture, pin constraint and use | Fallback |
|---|---|---|
| `asupersync` | Consume candidate `=0.7.0`, slim + process, defaults off | Bounded std supervisor |
| `franken-kernel` | Consume candidate `=0.7.0`, admitted contract call site (E500) | Owned core types |
| `franken-evidence`, `franken-decision` | Consume candidates `=0.7.0` (E500–E502) | Owned contract types |
| `frankensqlite` | Consume candidate `fsqlite =0.5.1` for ingest staging | CAS and rebuildable local indexes |
| `fastmcp-rust` | Consume candidate `=0.14.0`, admitted §34 subset only | `fquarry --json` |
| `frankentui` | M3 Consume candidate `ftui =0.11.1`, read views (§34, §S9, E530) | CLI and Markdown views |
| `franken_markdown` | Optional `=0.9.0` no-`batch` Consume candidate after M1 (R5 §2.10, B1 §6.2) | Plain Markdown |
| `franken_networkx` | Lift simplex at `16d42659c` (full commit in App. F.1) and Oracle `=0.4.1` (ADJ R4) | Owned min-cost flow |
| `frankenscipy` | Oracle `=0.5.1` stats, linalg, spatial, interpolate and opt | Owned kernels and SciPy/HiGHS |
| `frankensim` | Lift, Data and `matdb-pack` Oracle at `1db0c11699` (full commit in App. F.1; §37) | Local cards and owned kernels |
| Mining and forestry | Mining Lift at `f3134cb2` (full commit in App. F.1) and Pattern from both (§7, B1, R5) | Owned algorithms |
| Geometry/network | Pinned Oracle binaries, scoped FMT-GEO-1 producer/readback (§10) | Tabular input |
| `franken_accounting` | Worker at `455fd0fd` (full commit in App. F.1), verified binary (§39) | Signed outbox and workpapers |

Select exact tag features `slim-runtime-profile` and `process` for main. Keep `sqlite`, `service-protocols`,
`simd-intrinsics` and `nightly-outcome-try` outside that profile. For the mining lifts use tested reconciliation
limits, flow and certificate contracts only where the adapted normal route passes its own controls (§§16–17,
ADJ-X5-3/4). Parser and numerical dependencies each need a use record within their intended closure.

**FACT.** `slim-runtime-profile` at `v0.7.0` selects `runtime-core` and `native-runtime` (E508). Its source
conditions `portable_simd` on `simd-intrinsics` (ADJ R2). Feature meanings can drift at the same package version
(E505–E507). `fsci-stats`, `fsci-spatial` and `fsci-linalg` at `v0.5.1` require `portable_simd` unconditionally.
`fsci-interpolate` pulls spatial and linalg (ADJ R1, ADJ-P-2). The `ftui-runtime` optional executor edge can enable
asupersync default features (ADJ-P-3). Record the whole union, including optional features activated anywhere
in the graph. `frankensearch` and `frankengraphdb` remain outside the admitted graph (E528–E529, B1 §6.2).

**DESIGN.** `franken-stack.lock` persists `StackUseRecord` alongside the §36 `GateVerdict` release evidence and
consumes the §40.3/§40.5 `PlanEvidenceBundle` (`ADR-VERIFY-07`, `ADJ-E1-38`). Every source pin carries a full 40-hex
commit ID (or immutable package checksum), an optional git-bundle or source-archive digest for any commit absent from
a remote (`OPEN-PROG-3`), and an explicit §40.5 `EvidenceStatus` (`CheckedAtPinnedSource`, `ObservedWorkingTree`,
`ReportedInCompanion`, `NotReproducedHere`). Missing sources stay unresolved and never fall back to current HEAD.
`TargetGraph` binds the target triple, toolchain identity, runner receipt (`rch` worker or `dsr` release host,
`ADR-VERIFY-08`, `ADJ-E1-48`), lock and graph digests, runtime package IDs, feature union and any justified
exceptions. Git lifts bind commit and blob digests, registry sources their package checksums, workers and oracles
their executable and interface digests. Store the licence digest and admitted use scope. A source, graph, feature,
build, licence, protocol or target change reopens the affected rows.

```rust
struct SourcePin {
    locator: RepoOrRegistryLocator, commit_or_version: FullCommitOrVersion,
    archive_bundle: Option<Digest>, // git bundle or source archive in PlanEvidenceBundle (OPEN-PROG-3)
    evidence_status: EvidenceStatus, // §40.5: CheckedAtPinnedSource | ObservedWorkingTree | ...
}
struct StackUseRecord {
    consumer: ConsumerId, posture: Posture, closure: ClosureId,
    pin: SourcePin, plan_evidence_bundle: Option<Digest>, // set once BD-057 assembles the bundle
    source_digest: Digest, licence_digest: Digest,
    use_scope: UseScopeRef, targets: Vec<TargetGraph>,
    call_site: Option<SourceLocator>, admission_witness: Option<ReceiptRef>,
    fallback: DispositionRef,
}
enum Posture { Consume, Lift, Data, Worker, Oracle, Pattern }
struct RuntimeWitness {
    graph: Digest, target: TargetTriple, runner: RunnerReceipt, command: VerbId,
    occurrence: OccurrenceId, effect: DomainEffectKey, observed: TraceRef,
}
struct ParallelKernelAdmission { // optional intra-kernel parallelism beyond max_threads = 1 (ADJ-E1-42)
    kernel: KernelId, partition_scheme: FixedPartitionSpec, reduction_tree: ReductionTreeSpec,
    tie_break: TieBreakPolicy, accumulator_proof: AccumulatorRangeOrRefusalRef,
    fp_portability: Option<BitwisePortabilityProofRef>,
    speedup_report: MeasuredSpeedupRef, parity_receipt: ReceiptRef, // INT-NUM-001 1/4/16 threads
}
struct LocalModelWorkerSpec { // bounded local worker for §32 InferencePolicyArtifact (ADJ-E1-44)
    policy: InferencePolicyArtifactRef, binary_digest: Digest, weights_digest: Digest,
    serving_stack_digest: Digest, rider_disposition: RiderDispositionRef, // GATE-LIC-01 / KILL-PROG-LIC
    broker_socket: BrokerChannelRef, limits: InferenceLimits, // tokens, calls, exact USD, latency
}
```

**DESIGN.** A `StackUseRecord` or `LiftRecord` resolves its pin through the full commit or through
`SourcePin.archive_bundle`, which is the archive digest INV-SUB-4 needs. Its `plan_evidence_bundle` stays `None` until
BD-057 assembles the `PlanEvidenceBundle` that lists the record, and GATE-VERIFY-04 then checks that the archive
digests match. A record can be admitted, or a lift pass parity, with the field `None`. *Why:* BD-001.02 writes the M0
lock before any bundle exists, and an edge from BD-026 to BD-057 would hold the M1 loader behind all 15 M0 batteries.

`KernelCtl` (§13.4) supplies domain time and keyed randomness to the pure step; the serial `max_threads = 1` pure
kernel remains the M0–M1 reference alongside cross-world concurrency, and any intra-kernel parallel implementation
must earn an optional `ParallelKernelAdmission` (`ADJ-E1-42`). Paired replay preserves the same stable scenario
opportunities and registered draw slots for shared innovations across arms. Record the pinned RNG revision and
key/counter mapping in the replay evidence. Runtime adapts `Cx` checkpoints to bounded step admission, outside the
kernel. A company region scopes sessions, replicate work and the journal writer. A worker region scopes argv,
environment, permitted files, deadlines and exit capture. For local model workers under `LocalModelWorkerSpec`
(`§32.4`, `FP-6`, `GATE-GYM-08`, `ADJ-E1-44`), the runtime worker region isolates the local model process with no
general network, host filesystem or `fquarry-sealer` access, passing only the broker's authorized `FMT-ENV-1`
observation projection, recording responses for exact trace replay (while fresh executions remain statistically
qualified in `§32`), enforcing `GATE-LIC-01`/`KILL-PROG-LIC`, and requiring a new policy version within the same
`ClaimFamilyId` on any serving-stack, weight or endpoint change. `fquarryd`, if admitted, uses the same runtime
service boundary. Normal CLI operation exercises it with or without the service. Calendar time, elapsed wall time
and OS permissions are supervision evidence.

`exchange/<format-id>/<digest>/` carries FMT-EXCHANGE-1 objects. Ingest sends FMT-GEO-1 and FMT-CORPUS-1.
For each geography certificate, its producer pins the scope digest, evidence, and exact dated operands (§10.4).
On readback, check the predicate, path revision, world, applicable operand revisions and validity window
against the requested cut. Preserve scoped unknowns or expiries as such. Verify bytes, schema, length, intended
purpose, producer, parent head, evidence cutoff and source access before root-last publication (G-HEAD-1).

MCP sends FMT-ENV-1 over its framed local projection. CLI and MCP encode exact money and quantity components
with the same checked decimal-string codec (§§9.4, 12.4). Apply strict envelope decoding and the §12 no-claim
guard at both boundaries (ADJ-X1-4, G-ENV-1, G-NOCLAIM-1). FA consumes FMT-FAINTENT-1 at the worker boundary.
Reference kernels receive neither a host I/O handle nor worker types.

### 35.5 Invariants and guards

- **INV-SUB-1.** Every enabled cross-closure path uses shared wire types and a registered exchange or transport
  contract. Main carries no FA or FrankenSim dependency and no `fsqlite` graph edge (INV-P7, ADJ-P-3).
- **INV-SUB-4.** Every substrate, lift, oracle and worker pin resolves through a reachable full commit or a
  `PlanEvidenceBundle` archive with explicit §40.5 `EvidenceStatus`; missing sources stay unresolved and never fall
  back to current HEAD (ADJ-E1-38, ADR-VERIFY-07, OPEN-PROG-3, GATE-VERIFY-04).
- **INV-RT-1.** Main resolves exactly one runtime package ID per target. `fquarry-runtime` owns production
  `Cx` call sites. Domain results follow INV-P5. A runtime capability confers neither a §33 mandate nor a
  §13 commit disposition. The original domain effect key and expected head survive normal-route restarts.
- **G-SUB-1.** `xtask check-stack-use` compares package identity including source, full feature union, normal
  use site and measured evidence. Check target-specific dependencies, banned edges, `PlanEvidenceBundle` pin
  reachability and recorded exceptions. Validate executable/ABI, runner receipt (`rch`/`dsr`, zero
  `.github/workflows`) and rights at the boundary before any invocation (GATE-LIC-01, §38, ADJ-E1-38/48).
- **G-RT-1.** A cancellation or disconnect after possible publication resolves via the original occurrence
  and authority receipt. Observe child termination and reap before releasing its reservation. For local model
  workers, verify `LocalModelWorkerSpec` broker confinement (no network, host filesystem or sealer access),
  `GATE-LIC-01` clearance (`FQUARRY-REF-269` on a missing or stale `RiderDisposition`, ADJ-P-9) and canary silence
  before dispatch (`FQUARRY-REF-535`, ADJ-E1-44). Use
  G-EFFECT-1 and G-REPLAY-1 for commit and replay. Preserve the unknown state when the witness is missing.

### 35.6 Refusals and verbs

| Code | Exit | Trigger | Next action |
|---|---:|---|---|
| FQUARRY-REF-530 | 8 | Pin, feature union or runtime witness fails | `fquarry doctor --json` |
| FQUARRY-REF-531 | 4 | Optional closure, oracle or worker unavailable before dispatch | `fquarry robot-docs tour` |
| FQUARRY-REF-532 | 5 | Worker spawn or I/O failure, or deadline or cancellation abort, proven before possible effect | `fquarry doctor --json` |
| FQUARRY-REF-535 | 7 | Local model worker broker, endpoint or canary breach (rider failure: 269, §38.6) | `fquarry doctor --json` |
| FQUARRY-REF-232 | 8 | Exchange object fails verification (§13) | `fquarry ledger verify --head HEAD` |
| FQUARRY-REF-310 | 9 | Sim-local commit unknown (§33) | `fquarry action status --occurrence ID` |

`fquarry doctor --json` reports active closure, effective pins/features, target, runner (`rch`/`dsr`), gate receipt
and scoped fallback. `fquarry robot-docs tour` exposes admitted verbs and permitted next actions. `fquarry action
status --occurrence ID` resolves the Sim occurrence (§34). Stack inspection is read-only in all worlds. Sim may run a
budgeted model command under a mandate. Replay reads its permitted cut. Shadow reads tenant evidence under its grant.
Reality runs public reads and the scoped forecast lane. Missing worker receipts never turn into synthetic OK
envelopes.

### 35.7 Gates and kills

| Gate | Milestone and denominator | Acceptance and fallback |
|---|---|---|
| GATE-SUB-STABLE-01 | M0 exit, WP-04/BD-066 after BD-010/011 (BD-001, WP-01, publishes the candidate) | 2/2 stable native builds; narrow: verified nightly |
| GATE-STACK-USE-01 | M0 exit, WP-04/BD-066 after BD-010/011 (BD-001, WP-01, publishes the candidate) | date moves on a required row without a witnessed fallback; narrow: optional row withheld, or `asupersync` not admitted under KILL-SUB-RUNTIME |
| INT-AS-001 | M0 exit WP-04/BD-010, BD-011; M1 exit WP-17/BD-041 | One runtime ID, live context and retry |
| INT-NUM-001 | M0 exit WP-10/BD-021; M1 exits WP-14/BD-031 and WP-13/BD-029 | Pinned oracle parity and 1/4/16-thread witness |

The two native targets are `aarch64-apple-darwin` and `x86_64-unknown-linux-gnu`. For GATE-SUB-STABLE-01
both runs use the same package release and effective profile on the verification runner (`rch` workers; `dsr` for
releases; no GitHub Actions, ADJ-E1-48). A stable failure remains in the gate record. The release may take the
ADJ-P-2 nightly fallback only with separate 2/2 native build receipts for the same profile, the selected exact
nightly pin and the matching INT-AS-001 witness. Record the selected path in §45 (ADJ-R1-2). BD-001 publishes the
pinned candidate graph and build evidence for native intake without promising admission. BD-066 (WP-04), after
BD-010/011 and distinct from the M0 bundle BD-025 (ADJ-E1-37), checks the required live behavior against the
matching INT-AS-001 receipt, so BD-025 assembles already-issued receipts without a logical cycle.
A required Consume failure moves the date unless its kill names a witnessed `narrow:`, as KILL-SUB-RUNTIME does for
`asupersync`. Optional failed or missing rows stay candidate with an independently witnessed narrower scope
(ADJ-P-2/3, §45.3). **DESIGN.** At M0 the one required GATE-STACK-USE-01 row is `asupersync`. Under KILL-SUB-RUNTIME's
`narrow:` it is recorded as not admitted, and the witnessed std supervisor carries its scope. `franken-kernel`,
`franken-evidence`, `franken-decision` and `fsqlite` are optional M0 rows, because each has an owned fallback in the
table above. `fastmcp-rust` (M2), `frankentui` (M3) and `franken_markdown` (after M1) are not M0 rows. *Why:*
GATE-STACK-USE-01 moves the date only on a required row, so BD-066 needs each row's class before it runs. Clean-host
pin and bundle reproduction runs separately under §40's `GATE-VERIFY-04` (`OPEN-PROG-3`, ADJ-E1-38).

**TARGET.** In INT-AS-001 run `assert_deterministic_for_seeds` with the registered 1,000-seed LabRuntime protocol
at the pinned profile (E510–E511, B1 §6.1). Require replay parity for 1,000/1,000 seed pairs. Because the helper
uses `LabConfig::new(seed)` at the pin (`src/lab/oracle/determinism.rs:769–799@v0.7.0`), run explicit adverse
schedules with registered configs and assertions for cancellation/obligation outcomes, effect order and the
root-last invariant. For the seeded ensemble, the one-sided 95% zero-miss bound is
`1 − 0.05^(1/1000) ≈ 0.2991%` under independent sampling. Record coverage of scheduled cases directly.
Repetition of a deterministic schedule provides replay proof for that schedule. Require, on each target, an
independently observed native timeout/reap and lost-ack exact retry through an ordinary registered command.
A pre-publication cancel leaves zero committed effects. The lost-ack path yields one durable effect and one
terminal head, with zero second debits on retry (§13, GATE-LEDGER-01, ADJ-X1-3, ADJ-X8-1). For each stage
store command, target/build, runner receipt, trace, process witness and terminal receipt. WP-04 supplies the M0
ordinary-route intake fixture; WP-17 repeats the relevant assertions through the M1 wedge command before
its integration witness qualifies.

**TARGET.** INT-NUM-001 is staged as three §45.3 `exit` rows: M0 (`WP-10/BD-021`) runs the 50 frozen cases from B1's
`H-RAYON` protocol at 1, 4 and 16 threads (150 outputs per oracle build) plus M0 owned small-LP vs HiGHS and
binomial/alpha bounds vs SciPy; M1 adds production campaign-LP parity vs HiGHS (`WP-14/BD-031`) and production Tally
WLS parity vs SciPy (`WP-13/BD-029`). Record oracle build, cases, tolerances, residuals and maximum error. Require
50/50 matching triples to claim bitwise thread parity; an oracle mismatch moves the date, while thread divergence
narrows to a fixed witnessed thread configuration with no thread-parity claim (ADJ-R1-2). Any optional deterministic
intra-kernel parallel implementation (`ParallelKernelAdmission`, ADJ-E1-42) keeps the serial `max_threads = 1`
reference intact and must prove identical canonical outputs and refusal behavior at 1, 4 and 16 threads on both target
ISAs — including adversarial ordering, cancellation, proven exact-integer accumulator range (avoiding reassociation
overflow) and unchanged event identities and keyed exogenous draws — alongside a measured speedup on a representative
bottleneck; absent measured speedup, retain the serial path without treating it as a failed architecture. Sparse PDLP
also needs an independently verified feasible incumbent and certified bound (§§16, 21, ADJ-X4-2, ADJ-X5-4). Only an
independent verifier `Pass` qualifies the original stage scope (ADJ-R1-3). For a registered `narrow:` exit, retain the
original verdict and require independent proof of the reduced scope (§45.1).

**DESIGN.** BD-021's INT-NUM-001 battery freezes the 50 case ids and their expected thread-1 digests in
`h-rayon-roster.toml` within BD-013's trust root before the first run. B1:374 fixes the count and names no ids.
Tolerances follow the output class. Integer and exact rational outputs (cutoffs, exact binomial tails at rational `p`,
α partial sums, owned LP values) must equal their registered exact values. Owned exact LP against HiGHS uses
primal/dual residual and complementarity gap `≤ 1e-7` (§16, G-PLANT-2). A floating or transcendental value against
SciPy must round, on both sides, to the plan's printed figure, so the two lie within one unit of its last printed
digit (0.551135 allows `≤ 1e-6`). Thread parity compares BLAKE3 digests of canonical bytes. The §45.3
`ParallelKernelAdmission` controls map to the TARGET predicates above: *result* is identical canonical outputs under
adversarial ordering, *refusal* is the same code and exit under cancellation plus the proven accumulator range, *draw*
is unchanged event identities and keyed draws, and *cost* is the measured speedup. With no proposal at M0 the stage
records "serial reference retained", which is not a failure. A failed result, refusal or draw control narrows to the
serial reference with its own receipt and no parallel-admission claim. *Why:* the printed figure is the only
independently derived value for a transcendental case, and a tolerance looser than its precision would pass a wrong
kernel.

At M2, `GATE-VERIFY-03` is a capability under WP-22/BD-045 for the admitted `fastmcp-rust` closure; at M3 it
is a capability under WP-25/BD-046 for the admitted `ftui` graph. Bind the build, selected features and targets,
runner receipt and scoped §34 route proof. A failed conformance capability invokes KILL-SURF-WIRE and keeps only
the verified CLI scope (§45.3). Local model workers under `LocalModelWorkerSpec` enter confirmation under §32's
`GATE-GYM-08` (M3 protocol/canary capability, M4 confirmation capability, FP-6, ADJ-E1-44).

- **KILL-SUB-RUNTIME.** If INT-AS-001 still fails after one M0 fix cycle (BET-4), use the bounded std
  threads/sockets supervisor for authorized local work with the same owned obligation and recovery contract.
  At M0, `narrow:` independently witness local std supervision and record absent asupersync integration.
  Every required row still needs its own proof. At M1, `date moves` when the wedge lacks live `Cx`
  (ADJ-X2-1, GATE-GYM-01). A stable-only failure with working runtime may use the separately witnessed
  pinned nightly configuration under ADR-SUB-03.
- **KILL-GEO-1** (§10) applies to unqualified native GIS. **KILL-SURF-WIRE** (§12) applies to projection drift.
  The rights gate applies to the actual build, actor, beneficiary, access and workflow (ADJ-P-9, §38).

### 35.8 OPEN and claim ceiling

- **OPEN-SUB-1.** Runtime lead, M0. Resolve stable graph/build and activation witnesses on both targets.
  Default to candidate status and the documented fallback path until receipts exist.
- **OPEN-SUB-2.** Ingest and surface owners, M2 (TUI M3). Measure release graph, feature union and invocation
  behavior for prospective adapters. Default to isolated ingest and the verified CLI projection.
- **OPEN-LIC-1** (§38, ADJ-P-9) governs Restricted-Party-hosted evaluation and local/remote inference worker
  workflows. It requires the written licensor disposition covering the actual workflow before admission.
- **OPEN-PROG-3** (§44, ADJ-E1-38) governs pushing local FrankenSim (`1db0c11699…`) and FA (`455fd0fd…`) commits
  to a reachable remote or shipping them exclusively as `PlanEvidenceBundle` archives (owner, M0, default archive).

**Claim ceiling.** Graph proof governs dependency admission. Runtime traces govern the exercised normal paths.
Independent custody, legal release, model transfer and booked-money claims have their own predicates.

## 36. Crate atlas, layers, scope control

### 36.1 What it owns and decisions served

The atlas determines which owner changes a contract when a campaign decision crosses extraction, screening,
qualified stock, committed dispatch and cash. The milestone allows an operations team to exercise this chain
while later modules earn their own support. The release owner can check whether a verb is on the funded path,
which crate owns it and which evidence justifies activation (§§32, 34, 45).

**FACT (`CheckedAtPinnedSource`).** Mining's pinned snapshot (`f3134cb2`) counts 44 crate directories and 583,867
nonblank Rust lines with M0 still open. It records gates that accepted missing-source substitutions (E101–E106,
E142–E145, IW-13). The count is a historical project observation. Scope is governed by explicit packages, interfaces
and reachable verbs for the current milestone (§S7, §S9, ADR-WEDGE-01).

### 36.2 Verdicts on method

| Candidate | Verdict | Role |
|---|---|---|
| Early per-desk crates/verbs | KILL (H-B1-B, X1, ADJ-P-1) | Modules with future boundaries |
| Shared interchange and runtime API | KILL (H-B1-A, X1, ADJ-X1-4) | Thin wire and owned domain types |
| Scope allowlists and gate reruns | ADOPT (IW-13, B5 §6, ADJ-P-1/3) | Build and release enforcement |

### 36.3 Decisions

- **ADR-SCOPE-01. Modules first and splits by admitted use.** A module has a contract section, typed public
  boundary and forward dependency direction from the start. A milestone unlock authorizes evaluation of a split.
  Split when a qualified consumer needs an independent boundary, or the atlas calls for one at release. Require
  parity at the registered routes. Preserve persisted schemas during a packaging-only split. *Why:* delaying crate
  splits until an admitted consumer exists avoids off-wedge work while keeping dependencies explicit (lesson L1).
- **ADR-SCOPE-02. Record scope in one milestone registry.** `registries/scope.toml` binds enabled local packages
  and verb IDs to the current milestone, owner, consumer and required evidence. Use `registries/verbs.toml`
  for the route definitions (§34). A package budget is enforced through exact membership plus the count ceiling.
  Approval of the scope change and any newly required graph or surface evidence precedes activation. *Why:* a
  single machine-checked registry prevents unscheduled crates, stray verbs or unproved routes from shipping ahead
  of their milestone allowlist.
- **ADR-SCOPE-03. Separate measurement from milestone disposition.** Store denominators, controls and route
  inventories as `ScopeCheckEvidence` inside a §40.5 `VerifyBundle`. `fquarry-verify` issues the common
  five-state `GateVerdict` (`Pass`, `PassSelfVerified`, `Fail`, `Pending`, `Ineligible`; §40.5, ADJ-R1-3).
  A producer's own passing check records `PassSelfVerified` (the gate stays open; lesson L5). Only the
  verifier's independent-rerun `Pass` qualifies a required stage (§S5, IW-13, ADJ-R1-2/3, §§40–41).
  *Why:* an apparently passing run can omit a required route, calendar cut or negative control.
- **ADR-SCOPE-04. Build admission artifacts from clean immutable inputs from M0 and type independence.** Admission
  builds run on the verification runner (`rch` workers; `dsr` for releases; no GitHub Actions, ADR-VERIFY-08,
  ADJ-E1-48) from a clean immutable source tree (or digest-proved snapshot) starting at M0, recording every
  compile-time input in `CleanBuildManifest` and naming which §40.5 `IndependenceClaim` properties each receipt
  asserts (ADJ-E1-41, ADR-VERIFY-01/06). *Why:* delaying clean builds until M2 leaves M0/M1 admission vulnerable to
  untracked generated files or ambient environment drift, and a UID change alone proves custody rather than
  independent implementation or measurement.

### 36.4 Types and interfaces

**DESIGN (ADJ-P-1, §S9).** The atlas is cumulative by unlock. Main counts shipped workspace packages separately
from `xtask`. The shared wire source is a main member and a dependency in other closures, with one schema owner.

| Closure | Unlock | Package | Scope and module contracts |
|---|---|---|---|
| main | M0 | `fquarry-wire` | std+serde `envelope`, `exchange`, `noclaim`, `fa_intent` and `steplog` |
| main | M0 | `fquarry-core` | Typed IDs, units, time, money, kernel controls, contracts and authority |
| main | M0 | `fquarry-ledger` | `cas`, `journal`, `witness`, `replay`, `forecast_registry` |
| main | M0 | `fquarry-runtime` | Runtime regions, budgets, `supervise` and M1 `fa_bridge` spike |
| main | M0 | `fquarry-sealer` | `seeds`, `truth`, `open` and `custody` under a dedicated binary and OS account |
| main | M0 | `fquarry-verify` | Small audited-TCB `known_answers`, `oracles`, `scores`, `monitors` and `gates` |
| main | M0 | `fquarry-cli` | `fquarry` binary with generated `verbs`, `envelope` and `robot_docs` |
| main | M0 | `xtask` | Graph and scope checks, registry generation, lift checks, matdb-pack parity and gate records |
| main | M1 | `fquarry-materials` | `aggdb`, `methods`, `specs`, `qualification`, `approvals`, `blend` |
| main | M1 | `fquarry-plant` | `deposit`, `blast`, `slate`, `campaign` and `wash`, with M2 `whiten`/`screen` |
| main | M1 | `fquarry-tally` | Dry solids and water via `custody`, `recon`, `survey` and `conflict` |
| main | M1 | `fquarry-market` | Reach, allocation, dispatch, commercial, `logistics` and `public` |
| main | M1 | `fquarry-gym` | Episode kernel, `world`, `env`, `policy`, `baselines`, `arena` and `exploits` |
| ingest | M0 | `fquarry-mirror` | Non-agent account, snapshots, endpoint sentinel and explicit status |
| ingest | M0 | `fquarry-ingest` | Sources, rights, quarantine, dialects, projections, spine and compilation |
| oracle | M0 | `fquarry-oracles` | Dev-only harness and external producers (§§10, 35) |

`fquarry-core::contract` owns Claim, measurand, absence, UU, guards, typed authority, the DecisionCard schema
and qualification types during the early milestones (§§8–12, 18, 33, ADJ-P-4, ADJ-X5-7). A second qualified
consumer can justify `fquarry-claim` at an approved scope change. B2 and B4 seams start as modules. Confirmation
worlds are generated inside the sealer, which uses the shared episode kernel once M1 admits it. The offline
verifier has independent release keys and expected roots, a small documented trusted code base and independently
specified critical arithmetic and encoding tests; it checks wire-format bytes using audited admitted Rust primitives
rather than hand-written cryptography or an ad-hoc JSON parser merely to satisfy `std-only` (§34, §40.3
ADR-VERIFY-06, ADJ-E1-41, OPEN-SURF-13).

Other core modules are `ids`, `units`, `time`, `money`, `refusal`, `kernelctl`, `data_contract`, `registry` and
`authz`. **DESIGN.** BD-004 (WP-02) builds the `kernelctl` types and BD-007 (WP-02) the `registry` loader. BD-019
(WP-08) builds the `data_contract` types at the ingest boundary. BD-036 (WP-16, M1) builds the keyed draw boundary
over the pinned `fs-rand` Philox lift (§13.4, §37.4) and the §27.4 `AmbiguitySemantics` and `ReoptMode` in `contract`.
BD-006 (WP-02) builds the `contract` claim types and the DecisionCard schema at M0 (§27.4); the §18 qualification
types land at M1 with the owners that §18.4 names. BD-003 (WP-02) builds the v1 `fquarry-wire::fa_intent` DTOs
(§39.4). BD-008 (WP-03) adds `fquarry-wire::exchange` (FMT-EXCHANGE-1 and the §10.4 FMT-GEO-1 leaf DTOs), and BD-017
(WP-02) adds `fquarry-wire::steplog`, the e2e step-log library (§47). *Why:* every core module needs one owning bead,
and the sealed world is the first kernel that draws. Market also owns the `demand` and `routing` modules. Ingest keeps
`licence` and `confidentiality` contracts explicit at its boundary (§38).

| Unlock | Package candidates | Condition or source owner |
|---|---|---|
| M2 | `fquarry-logistics`, `fquarry-twin` | Split `logistics` and `public` on qualified uses |
| M2 | `fquarry-authz`, `fquarry-field`, `fquarry-decide` | §§24, 27, 33 authority and evidence boundaries |
| M2 | `fquarry-mcp` | Its own closure and §34 parity on admitted routes |
| M2 | `fquarry-geo` | Ingest only after a qualified use and GATE-GEO-04 (§10, ADJ-X1-7) |
| M3 | `fquarry-wash`, `fquarry-tui` | Qualified wash split and verified TUI read views |
| M4 | `fquarry-capital`, `fquarry-fa-bridge`, accounting pack | Company finance release (§§25–27, 39) |

Dependency direction is from drivers into owned domain interfaces and from those interfaces into core.
`fquarry-wire` can express bounded interchange without a core or runtime edge. Domain packages share interfaces
through core or consume owned event types in the permitted direction. Orchestration joins Tally, materials,
plant and market in the Sim company cell. Verify authorization and the writer fence at publication.
Ledger stores canonical events under §13. Packages never call back into the driver to perform I/O or look up
sealed truth. Cross-closure ingestion and MCP projections go through the contracts in §35.

```rust
struct MilestoneScope {
    milestone: Milestone, edition: Edition, packages: Vec<ClosurePackage>,
    verbs: Vec<VerbId>,
    required_exit_stages: Vec<Digest>, // §40.5 registered_stage, one per §45.3 exit row in this scope
    approved_change: DecisionRef,
}
// Reuse the canonical GateVerdict, IndependenceClaim and RunnerReceipt defined in §40.5 (ADJ-R1-3, ADJ-E1-41/48).
struct CleanBuildManifest { // mandatory for M0+ admission builds (ADR-SCOPE-04, ADJ-E1-41)
    source_tree: Digest, generated_sources: Vec<PathDigest>,
    allowlisted_env: Vec<(String, String)>, build_scripts_and_proc_macros: Vec<PathDigest>,
    toolchain: ToolchainDigest, lock_checksums: Digest, feature_union: Digest,
    runner: RunnerReceipt, // rch worker or dsr host; zero .github/workflows
}
struct ScopeCheckEvidence { // scope payload bound into a §40.5 VerifyBundle
    scope: Digest, target: TargetTriple, build_manifest: CleanBuildManifest,
    passed: u64, attempted: u64, required: u64, controls: Vec<ControlResult>,
    route_inventory: Digest, independence: Vec<IndependenceClaim>,
}
```

**DESIGN (exit-stage roster writer).** BD-068.01 writes the M0 `required_exit_stages` and BD-064 the M1 list into
`registries/scope.toml` before that milestone's scope measurement, one §40.5 `registered_stage` digest per §45.3 exit
row of the milestone, read from BD-014's stage-key registry. From M2 the scope child of each milestone epic writes its
list. GATE-SCOPE-01 refuses an empty list, or one that misses a §45.3 exit row, with `FQUARRY-REF-534` (exit 8).
*Why:* the bundle's roster check reads the list, and an unwritten list would pass vacuously.

### 36.5 Invariants and guards

- **INV-SCOPE-1.** `main` has the seven allowed M0 packages and adds only the five M1 packages through M1,
  excluding `xtask`. Ingest has at most the two named packages through M1. Activation of a verb, module boundary
  or workspace requires its registered milestone and consumer. A future ID in `robot-docs` can be exposed
  only with its unavailable status and permitted next action (§34). No `.github/workflows` path may exist in the
  repository (`ADR-VERIFY-08`, `ADJ-E1-48`).
- **INV-SCOPE-2.** A gate can close a milestone only with an independent rerun of the declared claim and controls
  against the exact release evidence manifest built from clean immutable inputs (`CleanBuildManifest`, ADJ-E1-41).
  A synthetic substitute is identified as such at ingestion, execution and rendering. A missing required input makes
  the real-evidence gate incomplete. Reconcile each receipt to its registered stage digest, milestone, release scope
  and declared `IndependenceClaim` properties (a UID change supplies `Custody` only). A narrower receipt names its
  approved fallback and preserves the original stage verdict under §45.1.
- **G-SCOPE-1.** `xtask check-allowlist` resolves local members and package edges per closure, compares registry
  and generated projections, verifies `CleanBuildManifest` inputs and runner identity (`rch`/`dsr`, rejecting any
  `.github/workflows` path, ADJ-E1-48), and checks planned vs active routes. Verify the actual parser and dispatch
  inventory, including aliases and each active transport. Parse each executable refusal remedy at its admitted
  milestone and scope. Reject early splits, back-edges, undeclared features, untracked generated inputs, and active
  verbs missing a proof or owner.
- **G-SCOPE-2.** Compare resolved graph and surface to `franken-stack.lock`, `registries/verbs.toml`, gate receipts
  and delivery docs. Require deliberate failing controls and equivalent independent rerun input and build scope,
  rejecting any receipt claiming `Implementation` or `EmpiricalMeasurement` independence from a UID change alone
  (`ADR-VERIFY-06`, `ADJ-E1-41`).

### 36.6 Refusals and verbs

| Code | Exit | Trigger | Next action |
|---|---:|---|---|
| FQUARRY-REF-533 | 4 | Verb or integration milestone unavailable | `fquarry robot-docs tour` |
| FQUARRY-REF-534 | 8 | Active scope diverges from allowlist, clean build or evidence | `fquarry doctor --json` |
| FQUARRY-REF-301 | 7 | World disallows the modeled effect (§33) | `fquarry robot-docs verb action prepare` |

The verification-runner scope check (`rch` workers; `dsr` for releases; no GitHub Actions, ADJ-E1-48) reports
closure, package, consumer, verb ID, milestone, build-manifest digest and proof gap. `fquarry doctor --json` reports
the effective build, runner and scope digest. `fquarry robot-docs tour` and `fquarry capabilities --json` expose the
admitted paths for the current context (§34). These reads never activate a capability. Sim uses the approved
mandates, Replay the registered cut, Shadow the tenant projection, and Reality the admitted public verbs.

### 36.7 Gates and kills

- **GATE-SCOPE-01 (M0–M4 `exit` TARGET; WP-01, producer beads distinct from milestone bundles under ADJ-E1-37).**
  Require exact milestone membership (`7` main at M0, `7 + 5 = 12` at M1 excluding `xtask` and `≤ 2` ingest through
  M1, then the admitted §36.4/§45.2 crate, closure and verb allowlists at M2–M4, including conditional `fquarry-geo`),
  a clean immutable `CleanBuildManifest` from M0 (ADJ-E1-41), zero `.github/workflows` paths (ADJ-E1-48), zero
  undeclared releases or dependency back-edges and zero active routes outside the scope/verb intersection. On a frozen
  control suite, accept 1/1 known-good scope and detect 12/12 negatives, each with its own receipt: (1) unscheduled
  local crate (incl. a 13th main member at the M1 ceiling), (2) out-of-milestone verb, (3) forbidden edge, (4)
  drifted feature manifest, (5) silent stand-in for a missing real input, (6) active alias to an unavailable route,
  (7) unparseable refusal remedy, (8) injected `.github/workflows` file, (9) mutated untracked generated source and
  (10) ambient env build input (each must fail or change the manifest digest), (11) a UID-only rerun claiming
  `Implementation` or `EmpiricalMeasurement` independence, and (12) an intentionally defective shared domain helper
  caught by an independent boundary oracle (ADJ-E1-41). In the independent milestone bundle
  control, supply one of the two M1 INT-NUM-001 production receipts in both slots; the omitted stage holds exit.
  At M0 the same control supplies the GATE-PLANT-01 receipt in both the GATE-PLANT-01 and GATE-TALLY-01 slots, and
  GATE-TALLY-01 is held as omitted (exit 8).
  A failure moves the milestone date under KILL-SCOPE-1 (§45.3, ADJ-R1-2). Only an independent verifier `Pass`
  closes this stage; `PassSelfVerified` leaves it open (IW-13, ADJ-R1-3).
- **KILL-SCOPE-1.** Stop promoting the offending package or route on any active scope or evidence-identity breach.
  Use the last qualified allowlist and registered wedge command. If its required evidence is unavailable, keep
  the capability pending. Preserve the evidence of drift for the scope owner.

### 36.8 OPEN and claim ceiling

- **OPEN-SCOPE-1.** Release owner, M0. Bind the independent runner, target set and initial allowlist to the first
  release manifest. Default to candidate scope and no milestone closure without independent proof.
- **OPEN-SCOPE-2.** Domain and release owners, before each split beginning M2. Name the consumer, migration and
  verification surface. Default to the current module and current registered commands.

**Claim ceiling.** Crate membership establishes scope. GATE-SEAL-01 independently supplies positive replay
and denied-read witnesses, and §S5 governs whether a capability can be called implemented.

## 37. FrankenSim and matdb expansion

### 37.1 What it owns and decisions served

The materials lead needs a dated, method-specific source card to select a feed prior for a limestone campaign.
Quality staff use separate lot evidence and the applicable approval to decide whether material can ship to a
specific use. The plant engineer needs an operating envelope before comparing CSS or a screen change at the
same feed, time basis and saleable-slate constraints. `aggdb` makes the source, method and applicability of
those inputs inspectable. §18 owns project/lot qualification. §16 owns operating feasibility and tier promotion.

**FACT (`CheckedAtPinnedSource`).** The tracked seed corpus at `1db0c116997d5a8fcbd06483c1ecb48b9de44578` (local
commit not yet pushed to a remote; governed by `OPEN-PROG-3`, ADJ-E1-38) contains 873 manifests and 6,397 claims,
with 6,218 uncertainty records marked `unstated` (97.20%, E297, E299, E300 corrected). The verified grep for the 18
listed aggregates method designators returned no matches at that pin (E304). Jining granite's strength card is
method-unspecified and its test refuses the specific strength query (E308–E309). Calcite and dolomite mineral cards
have explicit scope boundaries (E310–E311). The pin reports 17 L2 and 10 L1 capabilities, and has no dedicated matdb
or comminution maturity entry (E328–E332). Carded answers from its `material_answer` path are `Estimated` under its
colour rules (E323–E325). Both the local pin and reachable revision `986403454878a41ae315d4b88664c863264c00d8` sort
particle classes by decreasing diameter (an ordering check against KA-AGG-14, not a second breakage convention)
before the triangular recurrence in
`crates/fs-material/src/comminution/circuit.rs:6,231–268` and include `data/matdb/seed-v1/MINERAL_PROCESSING.md` and
`MINING_NONIDEAL_RESIDENCE.md` (tanks-in-series with explicit bypass and active/stagnant compartments, expressly
excluding settling, phase slip, changing fill level, chemistry and adsorption at line 98). Those counts and labels
describe the inspected artifacts.

### 37.2 Verdicts on method

| Candidate | Verdict | Role |
|---|---|---|
| JSON with matdb-like header | KILL (H-B1-A, X1, E315, E379) | Sealed local corpus precedent |
| Linked FrankenSim and drop-in circuit | KILL (H-B1-B, X1, ADJ-X1-6, R11) | Leaf lifts and algebra oracle |
| Typed pack and owner-routed feeder | RESURRECT (H-B1-C, ADJ-X1-1/2) | Local wedge and lawful expansion |
| Pack parity and claim contract | AMEND (H-B1-D, ADJ-X1-1/2/5) | Positive and negatives before bulk work |
| General-purpose replacement of matdb | KILL (H-B1-E, X1) | External oracles and owned evaluation where needed |

### 37.3 Decisions

- **ADR-SUB-04. Lift supported leaves by transitive source closure.** Freeze the audited FrankenSim revision,
  rights and all required blobs. Copy a leaf only when a local admitted consumer can exercise it on stable and
  verify its known answers against the pinned implementation. Keep dependencies and local adaptations visible.
  `fs-qty`'s `generic_const_exprs` and working-tree dependency edges are facts about the pin (E337–E338). *Why:*
  linking FrankenSim crates directly pulls nightly `fs-qty` and out-of-repo path edges (`fs-math` → `fsci-special`)
  into `main`, whereas audited leaf closures stay stable and verifiable.
- **ADR-QUAL-03** (§18). Use a local-first aggdb with a genuine dual-pack bundle. Keep catalogue metadata and
  law identities explicit. Send owner-routed data and independent checks only after scope, rights and parity
  pass. Compiled local pack bytes serve the admitted readers. The FrankenSim compiler runs on the verification
  runner (`rch` workers; `dsr` for releases; no GitHub Actions, ADJ-E1-48). *Why:* the pinned compiler admits
  material and constitutive sources in different profiles, while local use can be qualified independently of
  upstream acceptance.
- **ADR-QUAL-04** (§18). Model precision as a statement about method and result range. A reading's uncertainty
  is a claim about that observation. Keep these inputs separately typed in `MethodPrecisionPack` and
  `LotAssayRecord`. *Why:* published method precision cannot clear a lot hold or supply a missing measurement.
- **ADR-PLANT-03** (§16, ADJ-E1-01). Keep `SizeGridSpec` strictly ascending externally (where column-vector breakage
  to equal or smaller daughters makes `B` upper triangular), solve either by upward back-substitution or via a
  recorded decreasing-diameter permutation (as in FrankenSim `circuit.rs:6,231–268`) mapped back, preserve the
  explicit `(I − C)f` fresh-feed bypass, and register the effect of T1 on a supported decision alongside a paired
  compute budget. Validate the triangular internal solve with an independent dense oracle and `KA-AGG-14` at the
  same frozen feed and class order. *Why:* fresh feed can bypass the breakage zone and a reversed ascending
  recurrence drops coarse-to-fine mass (`250/3` vs `100` in `KA-AGG-14`).

### 37.4 Types, formats and interfaces

**DESIGN.** `fquarry-core::contract` owns the shared §18 types, which land at M1 with the owners that §18.4 names,
including the references to §16 material state, §18's `ProductionCapabilityCertificate` and its
`LotReleaseCertificate`; `fquarry-wire::exchange` carries them across closures, and the domain crates own their
evaluators. `fquarry-materials` owns the M1 reader, method catalogue, correlation interpretation and approval
evaluation. The upstream pack and local admission contracts travel together through CAS. Persist the
`AggdbBundleManifest`, `CatalogClaimIdentity`, `MethodPrecisionPack` and usage receipts from §18. FMT-AGGDB-1
describes the following bundle contract.

| Component | Required payload | Admission |
|---|---|---|
| Material pack | `frankensim.matdb-manifest.v3`, source `material-tsv-v1` | Individually compiled and byte-pinned |
| Constitutive pack | `frankensim.matdb-manifest.v1`, `constitutive-v1` | Law, units and operating limits |
| Bundle | Source/compiled roots, selector-index digest, compiler, edition, rights | Verify before publish |
| Usage receipt | Claim, query, source locator, bundle and full BLAKE3 | Scoped FMT-EXCHANGE-1 |

**FACT (`CheckedAtPinnedSource`).** The pinned compiler accepts manifest headers v1–v9 and uses semantics version
13. A manifest v2 or higher accepts only material/interface profiles and mixed profiles refuse (E315–E319, ADJ R3).
The compiler requires an explicit `redistribution` record of `permitted` (E316). A lawful verification-runner
fixture and a production pack each require their own use/redistribution evidence (§38, OPEN-QUAL-1, ADJ-E1-48). A
downstream-only law without an admitted upstream evaluator stays local with its own registry entry and goldens
(E327, R3 §7).

The material manifest names the source path and `material-tsv-v1` profile. Its `frankensim.matdb-source.v1`
TSV rows pair observation and source locator with stable claim IDs, typed scalar or curve values, and
uncertainty and validity records. Native v3 axes carry typed numerical coordinates
(`xtask/src/matdb_pack.rs:17–34,2183–2193@1db0c11699`). Store categorical program, method and project flags
in a canonical index bound into `AggdbBundleManifest`. Key the index by the complete `CatalogClaimIdentity`
and property; each entry names the compiled material-pack digest and exact claim ID. Reject duplicate or
ambiguous keys, absent required selector fields and dangling claim references. The local reader resolves
that exact key before loading the claim. The verification runner (`rch` workers; `dsr` for releases; no GitHub
Actions, ADJ-E1-48) reads the referenced native claim and independently validates its ID, source, value and unit
against the index and original record. The separate constitutive source binds model, parameter and validity.
Canonical units retain their audited conversions (R3 §§3.2–3.5, ADJ-X1-1/2).

```rust
struct LiftRecord {
    upstream: SourcePin, plan_evidence_bundle: Option<Digest>, // as in StackUseRecord (§35.4)
    files: Vec<SourceAndLocalDigest>, dependencies: Vec<LiftDependency>,
    rights: UseScopeRef, adaptation: PatchRef, consumers: Vec<ConsumerId>,
    fixture_set: FixtureSetRef, parity: Option<ReceiptRef>,
}
struct AggdbReadReceipt {
    bundle: Digest, query: QueryDigest, claim: ClaimId, source: SourceLocator,
    disposition: ClaimDisposition, digest: Digest,
}
```

`registries/lifts.toml` records original blobs, their SHA-256, local digests, adapter diff and complete transitive
file set. A consumed record matches after pin updates or is requalified. `xtask check-lifts` walks the closure and
`xtask check-lift-drift` reports changed upstream blobs. At `1db0c11699`, register the `fs-rand` Philox leaf with
`fs_math::det`, `dd` and `eft`. The `fs-ivl` expansion imports `fs_math::eft`. Hashing, evidence algebra and
predicates remain lift candidates with individually checked file closures. `useful_bound.rs` needs `claim_class.rs`.
`color.rs` needs evidence and certificate types defined in `fs-evidence/src/lib.rs`. Lift the colour algebra only with
a checked local type adapter and parity evidence against the pin. At mining
`f3134cb295a874e7118b36f50a57fecc2605e91e`, `fmine-geom::volcert` (closed-mesh volume, R2A-052,
`fmine-geom/src/lib.rs:15–16`) is a lift candidate for §17 survey volumes. Until its `LiftRecord` passes parity, §17
consumes compiled FMT-GEO-1 survey enclosures (`CompiledGeoArtifact.surveys`).

Keep the lifts at source-file scope. At this pin `crates/fs-math/Cargo.toml` calls for the sibling path
`../../../frankenscipy/crates/fsci-special` at `=0.4.0`, and `crates/fs-evidence/Cargo.toml` brings in `fs-qty`
with nightly `generic_const_exprs` (ADJ-X1-5, B1 §6.2). Require vectors for hash parity, bound/evidence
transitions and degenerate geometry. Philox vectors bind the RNG revision, key/counter layout,
stable scenario opportunities and draw-slot mapping (§13.4). Exact predicates can serve a qualified
compiled producer within the §36 atlas (ADJ-X1-7).

**DESIGN.** Persist method edition, axes, units, original reported text, source snapshot, evidence class and
support. Keep mineral, lithology, source facility and product sample as distinct identities. The TxDOT key
also includes issuer, `agency_catalog_program`, table, column, string producer and material codes with leading
zeros, publication/validity dates and the per-property project-testing flag. Use the source's reporting grain.
A catalogue rating is a program-scoped observation. Each project-specific test condition travels with its cell.

| Family | Axis or basis required by the reader | Positive control and important refusal |
|---|---|---|
| Gradation and minus-#200 fines | Sieve opening, mass fraction, edition | C136 ordering and C117 swap refusal |
| SG, absorption and density | C127/C128, OD/SSD, bulk/apparent, C29 | SG identity and crystal-density refusal |
| Durability and polish | LA grade/turns, salt, Micro-Deval method, polish scale | Refuse C131/C535 and Na/Mg swaps |
| ASR and shape | Test exposure/age, D4791 ratio, mass/count | Refuse C1260-to-C1293 inference |
| Comminution and strength | Crushing/mill Wi, mass basis, support, UCS/Is50 | Refuse unspecified granite method |
| Catalogue and qualification | Program, edition, cell flag, cut | Refuse wrong axis and hold missing test |

The SG control is `G_sb,SSD = G_sb,OD × (1 + A)` on compatible absorption and bulk SG. Preserve wet-wash
versus dry-sieve basis and specimen support. Refuse use of a ball-mill card to impute crushing Wi and an
agency-level result to fill a required project test (§18, E339–E343).

**FACT (`CheckedAtPinnedSource`).** Join the full June 30, 2026 concrete CRSQC to BRSQC Tables 1–9 (hot-mix and
surface treatment) on producer/material. The 65 matched keys differ on 57 RSLA, 50 RSMD and 54 RSAI values, with 64
keys differing on at least one of those three comparable numeric fields (X1, ADJ R12, E390, GATE-QUAL-01). For
`0050317/018` use the distinct program columns and preserve per-cell flags. CoTE number strings are inspectable as
source records. Numeric use requires the independently verified reporting unit and specimen context (OPEN-MATDB-1,
ADJ-X1-2).

Keep `s_r`, `s_R`, CV and `d2s` in dedicated precision statements by edition, statistic basis and level range.
A `d2s` statement compares two results. A claim uncertainty is about the reported value. Keep `unstated` absent
an admissible lot uncertainty. A registered Sim lab model may sample a shared bias with variance
`s_R² − s_r²` and a repeat error with variance `s_r²` when both are on the same basis, `s_R ≥ s_r ≥ 0`, and
assumptions and range are supported. In a Gaussian fixture its `1.96 s_R` band is model-derived. Carry that
label through `SpecCheck` and require separate project evidence (E317–E325, R3 §5.5, §18).

### 37.5 Invariants and guards

- **INV-SUB-2.** Pack source, compiled content, method/identity selectors, edition, cut and rights are verified
  together. Claims retain the source support and declared units at query and projection. No use of a digest
  prefix as an authoritative artifact identity (B1 §6.4, FMT-EXCHANGE-1).
- **INV-SUB-3.** Lift closure parity must match the admitted revision. A dependency blob, adapter or compiler
  semantics change reopens the corresponding gate. An old fixture remains a receipt for its original pin.
- **G-MEAS-1** (§8) and **INV-QUAL-3** (§18) require exact selector matches and the `Estimated`
  ceiling on FrankenSim answers and derivatives and preserve an independently supported observation's own class.
  Refuse cross-method, missing mandatory axes, unqualified extrapolation and provenance promotion.
- **G-QUAL-3** (§18). Check lawful use, exact receipts, two independent pack builds, local readback and negative
  controls before promoting a visible bundle head. Tier restrictions follow the actual rights in §38. Treat
  proprietary LIMS, prices, tariffs and precision cards as downstream-only with their scoped provenance.

### 37.6 Refusals and verbs

| Code | Exit | Trigger | Next action |
|---|---:|---|---|
| FQUARRY-REF-204 | 3 | CoTE reporting unit remains unknown | `fquarry aggdb query --property cote --raw-only` |
| FQUARRY-REF-210 | 3 | Colour ceiling | `fquarry quality evaluate-use --lot <l> --spec <s> --ship-at <t> --cut <c>` |
| FQUARRY-REF-116 | 3 | Cross-method or false-friend query | `fquarry aggdb query --property KEY --list-methods` |
| FQUARRY-REF-872 | 3 | Identity/program axis fails | `fquarry aggdb compile-pack --manifest PATH --validate` |
| FQUARRY-REF-873 | 3 | Profile/parity/rights fail | `fquarry aggdb compile-pack --manifest PATH --check-parity` |
| FQUARRY-REF-831 | 3 | Trapped class or envelope (§16) | `fquarry plant compare-tiers --regime ID --explain` |

The colour ceiling is `Estimated` (§37.5). Use the lot evaluation to check independent lot evidence at ship time.

In the bridge workflow use `fquarry aggdb compile-pack --manifest PATH --check-parity --json` to return the
pinned parity record for a permitted local bundle. The full argv, including validation mode, is in §18.7.
Use `fquarry aggdb query --producer CODE --material CODE --program KEY --json` for catalogue selection,
one of the two §18.7 query forms. It returns class, axes, evidence locator and scoped next action.
Independent upstream compilation runs on the verification runner (`rch` workers; `dsr` for releases; no GitHub
Actions, ADJ-E1-48). Sim may use a compatible card as a prior under its mandate. Replay uses frozen card and
compiler digests. Shadow may join scoped private LIMS as read evidence. Reality may inspect a permitted catalogue at
exact support. Keep `NoClaimFlags` on every projection.

### 37.7 Gates and kills

- **GATE-MATDB-01 (M0 `exit` WP-10/BD-021; M1 `exit` WP-12/BD-026, §18, ADJ-X1-1).** M0 requires a lawful positive
  dual-pack bundle. The M0 positive is §18.8's project-authored synthetic record set, whose `redistribution` record is
  `permitted` (E316). Independently build both component packs twice from the pinned inputs and compare output digests
  and the local readback's exact claim IDs (at M0, the verification runner's §37.4 read at the pinned build; at M1,
  the `fquarry-materials` loader), values, units, full usage digests and refusal readback. Run the 5/5 registered
  negatives (mixed v3/constitutive profile, wrong program, missing selector, numeric CoTE, unsupported `Validated`
  promotion), plus the separate swapped-claim-mapping integrity control below. Exercise two rows with identical
  producer/material/property and different programs, values and project flags; bind the index digest, refuse a swapped
  claim mapping in a separate integrity control, and compare both scoped readbacks before bulk authoring. M1 qualifies
  the loader path on the pinned FrankenSim build (`GATE-VERIFY-03`, `WP-12/BD-026`). For failed M1 loader parity,
  `narrow:` release independently verified fixed fixtures and withhold the failed pin/pack claims under
  KILL-PROG-MATDB (§42.2, §45.3, ADJ-R1-2/3). Each admitted family then requires 100% independent transcription
  agreement and 100% reader, identity and false-friend controls on a nonempty roster. Reuse GATE-QUAL-01 for method
  and true catalogue controls. Synthetic positive parity does not supply a lawful catalogue release. At M0, `narrow:`
  retain independently admitted typed local cards after pack parity failure (§45.3). A licence, confidentiality,
  custody or integrity failure (incl. the swapped-claim-mapping control) moves the date at either milestone (§45.1).
- **GATE-FSIM-DRIFT (M1 `monitor`, WP-12/BD-026; quarterly and every affected pin change).** Non-blocking monitor
  (§45.3, ADJ-R1-2): require 1 FrankenSim git revision across readers, registered lifts and parity tools, matching
  all `N/N` declared original blobs and `N/N` local adaptation records. Re-run the nonempty parity fixtures,
  compiler semantics/headers check, maturity and evidence-ceiling probes; withhold any affected pack on regression.
  A changed digest alone has no default promotion or automatic refresh.
- **GATE-PLANT-01 / GATE-PLANT-03** (§16, ADJ-E1-01). `b1_whiten_circuit_test.py` reproduces the direct adapter's
  missing 70.699661/250 and 85.340289/400 tph (28.2799% and 21.3351% in the two synthetic dry-feed cases, ADJ R11).
  Explicit `(I − C)f` restores mass parity within `2.9e−14 tph` in that fixture. Enforce `KA-AGG-14` (§16): in
  ascending `[fine, coarse]` order with `B = [[1, 1/2], [0, 1/2]]`, `C = diag(1/4, 4/5)`, `f = (0, 100)^T`, upward
  back-substitution or a recorded decreasing-diameter permutation (matching FrankenSim `circuit.rs:6,231–268`) gives
  `x = (200/9, 400/3)` and `p = (200/3, 100/3)` (total 100), whereas a wrong-direction ascending forward recurrence
  gives `x = (0, 400/3)` and total `250/3` and must fail. Include class reordering, zero classified feed, trapped
  classes and an independent dense-system oracle checking individual bin masses, circulating load and external
  closure. Algebraic parity qualifies only the circuit math. Promotion still needs the registered supported
  decision/feasibility flip and compute envelope at M2 (ADJ-X1-6, ADJ-P-12).
- **KILL-PROG-MATDB** (§42.2) / **KILL-QUAL-UPSTREAM** (§18). Failed loader parity withholds the pack and narrows
  to eligible typed local cards or the admitted fixed-fixture analog; upstream rights or maintainer rejection keeps
  the independently qualified local pack local. **KILL-PLANT-T1** (§16) retains T0 slates when Whiten adds no
  supported decision value or fails the paired budget.

### 37.8 OPEN, upstream asks and claim ceiling

| Ask | Requested acceptance witness | Interim |
|---|---|---|
| UA-FSIM-1 | `method-precision-v1`, `AggregateTestContext` and omission checks | Local method/edition and axes |
| UA-FSIM-2 | Aggregates namespace and machine-readable rights, compiled card and guide | Scoped local pack |
| UA-FSIM-3 | Crushing Wi and size-partition law keys with oracles | Owned cards and T0 baseline |
| UA-FSIM-4 | Typed source receipts, full digest and parameter uncertainty | Local receipt and claim ceiling |

The materials lead routes UA-FSIM-1 and UA-FSIM-2 by M1. The plant and verification leads route UA-FSIM-3
and UA-FSIM-4 by M2. These asks do not gate an already eligible local pack.

The feeder starts with a lawful TxDOT subset or an open, method-keyed rock card, one guide and a compiled
oracle patch. Extend to qualified limestone, traprock, sand and gravel and recycled-material measurements.
Stage LTPP SG/gradation and RCA/RAP/slag data after rights and one end-to-end consumer are verified (R3 §5,
B1 §6.4). D3042 carbonate stoichiometry and the Whiten triangular internal solve can contribute independent
oracle tests for existing laws (E311, E333–E336). FrankenSim's `MINERAL_PROCESSING.md` and
`MINING_NONIDEAL_RESIDENCE.md` (`ResidenceFlows` active/stagnant compartments, bypass, stops and restarts;
verified at both `1db0c11699…` and `9864034548…`, ADJ-E1-38) are scoped transient-material reuse candidates, not a
drop-in pond clarification model; any requalification must preserve their explicit exclusions of settling, phase
slip, changing fill levels, chemistry and adsorption (`GATE-WASH-02`, §16). Owner routes accepted data/test patches
within the upstream ratchet. Record an uncompiled proposal as such. Maintain method precision, local correlation
cards and any company-specific measurements in the scoped local store.

- **OPEN-MATDB-1** and **OPEN-QUAL-1** (§18). Materials/data and legal owners confirm the exact CoTE unit and
  the source/precision rights. Default to raw-only CoTE and no unapproved export or precision use.
- **OPEN-SUB-3.** Materials lead and upstream maintainer, M1 for first feeder disposition. Freeze rights,
  independent transcriptions and compiled readback. Default to locally admissible cards only and preserve the
  scoped analog. A future dependency convergence question requires a new ADR after v1 (INV-P7).

**Claim ceiling.** Compiler parity verifies bytes and interpretation. Catalogue ratings, simulated precision
and correlation values support their declared use. Lot clearance remains an independently evidenced
project decision (§18).

## 39. franken_accounting bridge and upstream asks

### 39.1 What it owns and decisions served

At close the controller ties scale tickets, billed wet tons, costed dry tons, carrier settlement and cash to
one period and book. A yard-bound load can reduce quarry stock and create carrier accrual while the group
still owns the lot in transit. Product revenue depends on a separate recognition event (§§17, 20, 22, 25).
The domain keeps custody, valuation, tax inputs and the policy cut. The bridge tracks reviewed monetary intents
and receipts so the controller can distinguish an open source gap, a draft, a posted effect and a send whose
outcome is still unknown.

**FACT (`CheckedAtPinnedSource`).** At FA `455fd0fd5f3a4b512f54685e96249924362e4385` (local commit not yet on a
remote branch; `OPEN-PROG-3`, ADJ-E1-38), the registries have no default aggregate mass or volume unit, the reviewed
feed folds gross detail by account, unit, side and dimensions, and the detail CLI admits six line-item fields
including entity and party (E408–E409, E414–E420). Ordinary journal dimensions follow a different interface
(E418). `fa consolidate` is a read over supported book scope and omits unrealized profit in inventory
(E421–E424). FA excludes tax/GAAP policy inference and ERP inventory from its own scope (E397, E440). The README
at this pin reports RED for revision `46e48c36102d` (`README.md:16@455fd0fd`). Its plan records SoD partial and
V34/V38 unproven (E398–E400, E443, X1 audit of B1:94–95). Runtime conformance at `455fd0fd` is pending. At
`455fd0fd`, `crates/fa-journal/src/external_subledger/manifest.rs` is absent, whereas reachable commit
`f32c64a610fc1a3ab19f950d4f98057927ee29f9` (diverged history, `CheckedAtPinnedSource`) adds `manifest.rs`
(`ExternalFeedManifest`: up to 4,096 child batches, 4,096 gross total cells, 1 MiB manifest bytes and 8 MiB report
bytes while keeping the 128-row / 32-summary-leg / 8,192-byte child detail caps, ADJ-E1-36). Source inspection, a
native fixture and operator evidence have different coverage.

### 39.2 Verdicts on method

| Candidate | Verdict | Role |
|---|---|---|
| Headline ASP and EBITDA as accounting inputs | KILL (H-B8-A, X7) | Definition-typed public metrics under §25 |
| Journal as parcel and policy authority | KILL (H-B8-B, X7) | Domain subledgers and FA monetary effects |
| Full replacement close | AMEND (H-B8-C, ADJ-X7-2) | Deterministic Sim fold, `NotBookedInFA` |
| Receipt-backed posting | AMEND (H-B8-D, ADJ-P-5, ADJ-X7-1/8) | Digest-pinned subprocess |
| Worker per scored effect | KILL (H-B1-B, X7 §2.1, ADJ-X7-2) | Sampled conformance and audit |

### 39.3 Decisions

- **ADR-ACCT-21. Put the gym fold over the same `EconomicEvent` stream and qualify domain accounting separately.**
  The local pure-Rust fold scores every assigned world at exact amount basis and records `NotBookedInFA`. Freeze
  the sampled audit worlds and the money/coverage projections in advance. Recompute the paired projections through
  the FA fixture path and compare exact amounts and source roster. Bridge and fold parity never certifies domain
  accounting policy; §25's independent `AccountingPolicyOracle` (`GATE-ACCT-03`, `KAT-AGG-17`, ADJ-E1-35) qualifies
  source completeness, business classification, arithmetic, bridge identity, actual booking and consolidation as
  separate `AccountingQualificationResult` fields starting from raw contracts, tickets, custody, invoices and
  instruments. Preserve decision results as model conditional (§32, ADJ-X7-2). *Why:* the planning model estimates
  about 65,733 worker-seconds for 557,056 posts against a 43,200 CPU-s budget, and parity between two consumers of
  the same pre-classified `EconomicEvent` stream cannot catch a shared wrong-but-balanced classification.
- **ADR-ACCT-22. Use a single reviewed slot per book effect.** A slot carries immutable intent and plan bytes,
  the effect roster, the outbox key and the exact grant tuple supplied for the plan. The outbox advances by
  revision within one fenced book writer. A lost receipt leaves the slot live for reconciliation, which closes
  over the same effect coordinates. This keeps the retry boundary distinct from Sim commit (§33, ADJ-X7-1). *Why:*
  binding one fenced slot and grant tuple prevents duplicate book postings or key drift after a lost ack or grant
  rotation.
- **ADR-ACCT-23. Keep only reviewed money and evidence references in the worker.** Cross the boundary at the
  registered money scale and rounding rule, leaving tons, survey, product-use and carrier basis in §25's
  workpapers. Choose a single native event or summary posting owner. Preserve gross legs and dimensional
  evidence. A local combined elimination worksheet has its own scope and provenance (E420–E424, ADJ-P-5). *Why:*
  FA `455fd0fd` has no aggregate mass/volume units or ERP inventory scope, so physical and tax custody belong in
  §25 workpapers while FA owns monetary effects.
- **ADR-ACCT-24. Qualify the bridge at the scheduled levels.** M0 runs the KAT battery at the pin. M1 exercises
  the native worker in `fquarry-runtime::fa_bridge` on bounded fixtures. M2–M3 admits tenant-gated two-period
  Shadow comparison. M4 unlocks `fquarry-fa-bridge`, accounting pack and receipt-backed company book status
  after independent admission. A Shadow close reconciles against operator-provided evidence read-only
  (ADJ-X7-8, §§24–25, 33). Any local write capability is confined to an admitted disposable Sim book. *Why:*
  staging isolates pin conformance and retry safety before tenant closes or posted-book claims depend on them.
- **ADR-ACCT-25. Evaluate FA's native population manifest before building a parallel outer protocol.** Before
  designing a custom outer batch-completeness protocol, evaluate FA's native `external_subledger/manifest.rs`
  (`ExternalFeedManifest`, `CheckedAtPinnedSource` at `f32c64a6…`, absent at `455fd0fd`) as a candidate under an
  explicitly qualified pin (`OPEN-PROG-3`, ADJ-E1-36). Keep independent source-system completeness and coverage
  proof local/domain-owned (§25) and map it to FA's declared population verification without assuming manifest
  equality proves source truth. *Why:* adopting an upstream population manifest when a qualified pin exposes it
  avoids duplicating batch-manifest logic while preserving local ownership of source completeness.

### 39.4 Types and subprocess interface

**DESIGN.** FMT-FAINTENT-1 is the thin `fquarry-wire::fa_intent` contract. BD-003 (WP-02, M0) builds its v1
`FaIntentEnvelope` and `PostSlotKey` wire DTOs, whose `world` and `site` fields are wire projections of the core ids
(§12.4). BD-054's M0 slice writes its outbox intent through them. BD-042.02 (WP-18, M1) adds `PostSlot`,
`PostSlotState`, `VerifiedFaReceipt`, `FaCapabilityEvidence` and `FaPopulationManifestEval` in
`fquarry-runtime::fa_bridge` and maps each key to its typed core ids. *Why:* INT-SLICE-002 writes an intent at M0,
before WP-18 exists, and `fquarry-wire` has no core or runtime edge. §25 owns domain `EconomicEvent` classification,
support, policy and amounts. The bridge consumes versioned immutable intent and authorized book coordinates, verifies
the worker contract and stores slot transitions in the ledger/CAS. Use FMT-ENV-1 with the exact decimal-string codec
(§§9.4, 12.4) for external outcomes and FMT-EXCHANGE-1 for released evidence. Admitted schemas carry exact decimal
strings and signed canonical bytes. Runtime and exchange seams reuse P2 §13's per-profile durable publication
(ADR-LEDGER-05) and bounded readers (ADR-LEDGER-08) rather than restating them. Secrets and rights material stay in
the scoped credential store. Persist exact grant selectors and a protected credential binding by reference, including
subject, profile, scope, issued validity and capability commitment. Envelopes expose authorized references and
redacted diagnostics.

```rust
struct FaIntentEnvelope {
    schema: SchemaId, key: PostSlotKey, world: WorldRef, cutoff: CutRef,
    policy: Digest, source_root: Digest, effects: EffectRosterRef,
    gross_fold: Digest, intent_body: ArtifactRef,
}
struct PostSlotKey {
    book: BookId, branch: BranchId, owner: EntityId, site: SiteId,
    family: PostingFamily, period: BookPeriod, generation: Generation, part: PartId,
}
struct PostSlot {
    key: PostSlotKey, revision: Revision, outbox_key: IdempotencyKey,
    worker_pin: FaPinRef, binding: OriginalGrantTuple, intent: ArtifactRef,
    effect_reservation: BookEffectReservationRef,
    review: Option<ReviewRef>, plan: Option<PlanRef>, state: PostSlotState,
}
enum PostSlotState {
    Prepared, Reviewed, Planned, Sent, Committed(VerifiedFaReceipt),
    Unknown(DispatchRef), Refused(VerifiedNoEffect), Quarantined(DiscrepancyRef),
}
enum FaCapabilityEvidence { SourceObserved, ApiReachable, RuntimeWitnessed, Missing } // ADJ-E1-36
struct FaPopulationManifestEval { // candidate check before any parallel outer manifest (ADR-ACCT-25)
    fa_pin: SourcePin, native_manifest_evidence: FaCapabilityEvidence,
    expected_roster: ExpectedSourceRosterRef, // local §25 source-truth completeness
    child_commitments: Vec<Digest>, gross_debits: Money, gross_credits: Money,
    zero_population_declaration: Option<ZeroPopulationWitnessRef>,
    manifest_equality: GateVerdict, source_coverage: GateVerdict, // kept distinct (KAT-AGG-19)
}
```

A verified FA receipt binds binary/build and envelope schema, book and branch, entry/sequence and as-of cutoff,
reviewer/posting authority, idempotency/effect digest and certificate. A book read without an exact entry and
matching effects can contribute a recovery lead. Verify `fa tb`, replay/statement certificates and `.fab`
bundles only for their authorized coordinates. Compare against an independently expected source/slot roster
under §13's custody and completeness checks (E437–E443, R4 §§2.1, 3.11–3.12).

| Step | Durable record and required check |
|---|---|
| Prepare | Freeze source cut, policy, detail root and gross fold. Atomically reserve the book effect roster. |
| Review | Bind the exact source document/intent to an authorized reviewer distinct from the uploader |
| Plan | Bind exact dry-run plan bytes, original grant tuple and idempotency key |
| Send | Fence by book/slot and persist `Sent` with immutable inputs before dispatch |
| Commit | Verify exact receipt, effect digest, authority and coordinates before recording `Committed` |
| Reconcile | Read the existing slot and recover the same authorized FA receipt or retain `Unknown` |
| Correct | Prove prior disposition, then link review, reversal or supersession and new generation as applicable |

For native AR/AP use a witnessed `fa invoice`/`fa bill` route. For ordinary money summaries use reviewed
`PostEntry` with supported registered dimensions and the exact Workpaper digest. For native detail use a
complete balanced batch and both legal and measured limits. A detail record at this pin has `source_digest`,
`account`, `side`, `amount`, `entity` and `party`. Registered `region` can appear on a qualified ordinary
`PostEntry`. Fine-grained lot, haul zone and tax property stay in evidence. Product charge, customer freight,
carrier cost and internal freight each retain their §25 classification. Rounding is the registered bridge rule
(G-MONEY-1, OPEN-CORE-1, ADJ-X4-6, ADJ-X7-9).

**DESIGN.** Verify the exact `455fd0fd` build, binary digest, exit/refusal registry and recognized response
schema. Supervise `fa --json` by exact argv in a fresh bounded workdir, with allowlisted environment, explicit
book/branch and a supervised file root. At this pin admit exact-plan posting only on TRUNK, as required by
`crates/fa-journal/src/plan.rs:584–624@455fd0fd`. Any other write coordinate needs separate admitted support.
Qualify any `fad` route and daemon digest separately if used. Use
`post --intent ... --dry-run --plan-out ...` or reviewed `subledger feed --dry-run --plan-out ...` as admitted.
Commit via `commit --plan` under the original still-valid capability, including its exact grant arguments
(for the X7 feed fixture, `--grant read --grant post`). A dry run consumes no posting key (E438). Compare
status and certificates after the call. A timeout/reap can prove process termination while the durable book
outcome remains unknown (ADJ-X1-3, ADJ-X7-1, §35).

A restart reads the existing slot, never derives a new key from wall-clock, retry count or current grant.
An authorized same-capability recovery can replay the exact plan and match `already_recorded` to the original
entry/sequence. On expiry or rotation, use a scoped read-side lookup of the exact intent and reconcile with
verified receipt effects. `FA-REF-034` is a plan/capability diagnostic. Recover the original sequence and effects
from authorized read evidence before resolving that earlier send. Absent a conclusive outcome the slot stays
`Unknown` (exit 9), including when the rotated grant only proves the original plan can no longer be used
(`crates/fa-journal/src/plan.rs:584–624@455fd0fd` checks capability before recorded-plan lookup). A definitive
non-effect requires either proof no commit-capable dispatch occurred, or an authoritative lookup covering the
exact original intent and effect roster at a book cut after the last possible commit, with the original worker
reaped and the writer fenced. A stale snapshot, partial lookup, generic conflict or mere absence of a receipt
leaves the slot unknown. Only a verified non-effect permits a re-reviewed replacement. An economic correction
after a resolved commit needs linked reversal/supersession. The unknown predecessor remains fenced in both
cases until resolved (ADJ-X7-1, X7 §2.1, INV-LEDGER-2).

### 39.5 Invariants and guards

- **INV-ACCT-3.** Under the fenced writer, index `(BookId, BranchId, DomainEffectKey)` to one posting owner.
  Check and reserve the complete roster in the same ledger transition that creates its slot. A collision
  returns the recorded owner or a conflict. Keep ownership across native and summary modes, family, part,
  generation and retry. Retain reservations through unknown outcomes and mark fulfilled effects permanently.
  A verified non-effect permits an explicit linked replacement. A committed correction names its predecessor
  and has distinct reversal or replacement effects. A send freezes bytes, key, pinned route and grant tuple.
  Outbox history and acknowledgment remain auditable (§25 INV-ACCT-1, §13 INV-LEDGER-2, ADJ-P-5).
- **INV-ACCT-4.** Book status follows the verified FA receipt. Report a verified booked subtotal and separately
  list unresolved slots and their planned amounts when authorized. `Sent` and `Unknown` contribute a typed
  unresolved amount to total book status. Only a verified non-effect contributes a resolved zero for the slot.
  A local fold stays `NotBookedInFA`. An unresolved slot blocks close (ADJ-X7-1/2).
- **G-ACCT-3.** Bind quantization and scope, enforced byte/row/leg limits, review independence, exact plan and
  grant before spawn. Validate receipt fields and effect coverage before posting status. Preserve `Unknown`
  whenever the sender cannot verify the effect or its absence. Apply §25's G-ACCT-2 and §33's mandate guards.
- **G-ACCT-4.** Compare the expected slot list, FA receipts, local amounts, cut and exact source roots, and map
  local source-completeness evidence to FA's native population manifest when evaluated under a qualified pin
  (`ADR-ACCT-25`, `KAT-AGG-19`). A signed balance or FA manifest equality alone leaves source-system omissions and
  domain classification errors visible (`AccountingPolicyOracle`, `GATE-ACCT-03`, `KAT-AGG-17`, ADJ-E1-35/36). A
  witnessed dimension round trip is required before exposing an indexed financial result by that dimension
  (E418–E420, G-WITNESS-1).

### 39.6 Refusals and verbs

**DESIGN.** Decode known upstream exit and code combinations at the pinned schema. Preserve upstream `FA-REF`
and coordinate in scoped diagnostics. Generate the repair from the registered `fquarry` routes. A verified
post-send refusal can use its typed disposition. Any post-send ambiguity takes precedence and returns 9.

| Local code | Exit | Upstream result or bridge condition | Scoped next action |
|---|---:|---|---|
| — | 0 | Exit 0 and verified result or matching receipt appropriate to route | `fquarry acct status --slot ID` |
| FQUARRY-REF-501 | 2 | Exit 2 with caller-supplied invalid input | `fquarry robot-docs verb acct close` |
| FQUARRY-REF-502 | 3 | Accounting law or feed cap | `fquarry acct close --period <p> --as-of <cut> --explain` |
| FQUARRY-REF-503 | 4 | Exit 4, admitted book or worker unavailable before effect | `fquarry doctor --json` |
| FQUARRY-REF-504 | 5 | Exit 5, foundation failure before possible effect | `fquarry doctor --json` |
| FQUARRY-REF-505 | 6 | Exit 6, stale plan or definite no-effect conflict | `fquarry acct status --slot ID` |
| FQUARRY-REF-506 | 7 | Review, grant, period or SoD block with no possible effect | `fquarry acct status --slot ID` |
| FQUARRY-REF-507 | 8 | Exit 8, pin/schema, manifest or receipt check fails | `fquarry acct verify --close REF` |
| FQUARRY-REF-508 | 9 | Outcome unknown after possible send | `fquarry acct reconcile --slot ID --json` |

Malformed internally generated argv or unexpected upstream exit/code combinations signal adapter verification
failure before effect. Translate a positively diagnosed grant mismatch on a never-sent slot as an authorization
block. After any earlier possible send, an upstream conflict or grant refusal leaves the slot at exit 9 until
its original effect is verified. Policy uncertainty stays a scoped domain blocker preserving the raw financial
event rather than a posting refusal (`ADJ-E1-35`). Exit 9 remains distinct from FQUARRY-REF-310 and from domain
`Indeterminate` 0/4 (§§12, 25, 33). Unknowns surface through `acct status --slot ID --json`, which is a read, and
`acct reconcile --slot ID --json`, whose default is scoped read-side resolution. Exact-capability retry is a
dedicated admitted recovery transition with its original authority check, available only to the fixture supervisor
in Sim. `acct close --period PERIOD --as-of CUT --explain` and `acct verify --close REF` expose effects, blockers
and coverage (§25). No surfaced remedy constructs a fresh posting key from an unknown outcome.

Sim agents see model cash and `NotBookedInFA`. Eligible fixture authorizers can inspect the isolated worker
receipts. Replay reconstructs stored states and verified receipts at the cut. Shadow reads imported evidence,
compares an operator-held book cut and prepares drafts in tenant scope. Reality sees eligible public metrics
and scoped reads. All return requested and effective cuts, scope, outcome status, refusal and `next_actions`
with the §12.4 FMT-ENV-1 exact decimal-string codec and constant-false flags (G-NEXT-1, INV-P3).

### 39.7 Gates and kills

**FACT (`CheckedAtPinnedSource`).** The native reviewed-feed caps are 128 rows, 32 summary legs and 8,192 canonical
detail bytes (E414, `crates/fa-journal/src/external_subledger.rs:38–40,132–163@455fd0fd`). The 8,192-byte intake
buffer (`crates/fa-cli/src/intake.rs:18–19,70–103@455fd0fd`, ADJ R5) is a read chunk; the operation's registered
budget separately limits raw input (`MAX_INTAKE_BATCH_BYTES = 64 MiB` / document store limit). At `455fd0fd`,
`DIMENSION_KINDS` (`crates/fa-model/src/ids.rs:444–485@455fd0fd`) registers `region` and omits `location`. For
the deliberately minimal fixture encoding, 65 header bytes plus 73 bytes per dimensionless row implies
`floor((8192 − 65)/73) = 111` rows. At 111/112/128 rows the sizes are 8,168/8,241/9,409 bytes. A larger header
or dimensions reduce the feasible count. Preflight canonical detail bytes, legs and rows, and bound raw JSON
under the bridge's route budget. The gross fold and independent review are separately required (E419–E420,
B8 §3.2, X7 §1).

**FACT (`ObservedWorkingTree` diagnostic; never counts toward a gate).** X7 and the adjudicator observed 111 rows
accepted, 112/128 refused `FA-REF-192`/3, 129 rows failing usage, `region` available and `location` rejected in
dimension registration, `FA-REF-111`/7 on self-review, and `FA-REF-034`/6 on a mismatched grant. Their
`target/debug/fa` binary differs from `455fd0fd` (ADJ §11, `planning/brenner/analyses/ADJ_lead_X1-X8.md:276@a597fdf`,
`planning/brenner/deliverables/scripts/x7_agy2_b8_audit.py`, ADJ-E1-38). Pinned-build runtime qualification is
pending: run it on the verification runner (`rch`/`dsr`, ADJ-E1-48) and record exact argv, byte counts, exit and
envelope, body and binary digests, receipts and effect-count oracle.

**TARGET (GATE-FA-01; §45.3 stages).** M0 `exit` (`WP-10/BD-016`; `narrow:` independently proved workpapers) runs
KAT-AGG-16 at the pinned `455fd0fd` build (alongside GATE-ACCT-01 KAT-AGG-01..15 in `BD-021`).
Register the KAT-AGG-16 observations below. Use the source arithmetic and working-tree observations to set
cases and record actual outcomes independently on the target pin.

| Case | Required outcome |
|---|---|
| 111 minimal balanced reviewed rows | Accept measured 8,168 B and verify gross fold and one effect |
| 112 and 128 minimal rows | Refuse both by byte cap (`FA-REF-192`, exit 3) |
| 129 rows | Refuse before encoding or effect (usage exit 2) |
| Bounded padded detail JSON | Raw input over 8,192 B within route budget encodes to the same accepted detail |
| `region`, `location`, extra feed field | Ordinary `region` round-trips. Other two refuse. |
| Self-review and missing grant | `FA-REF-111`/7 and `FA-REF-034`/6, both with zero effects |
| Lost ack, same capability | Exact plan recovers original entry/sequence, one effect |
| Lost ack, rotated capability | Matching receipt proves one effect; read miss at a stale or partial cut exits 9 |

**KAT-AGG-19 (FA population controls; `ADR-ACCT-25`, ADJ-E1-36).** Two halves with separate verdicts. Fixture in
exact cents, every child balanced: expected children `C1` 125,000, `C2` 40,000 and `C3` 7,500 (gross debits = gross
credits = 172,500; net 0). Controls: (1) deliver `C1` and `C2`: net 0 agrees, gross 165,000 ≠ 172,500 and key `C3`
is missing; (2) add an unexpected `C4` of 6,000: gross 178,500 and key `C4` is extra; (3) drop `C3` and add `C4` of
7,500: net and gross both equal 172,500, so only the key roster and child commitments detect it; (4) an empty roster
without an explicit supported zero-population declaration refuses (`FQUARRY-REF-507`, exit 8); (5) changed child
bytes fail the expected commitment (`FQUARRY-REF-507`, exit 8); (6) source-system truth and coverage stay a separate
verdict from any manifest equality. The *local roster half* runs (1)–(4) and (6) at `455fd0fd` against
`FaPopulationManifestEval.expected_roster`, §25's `CloseCell.expected_effects` and the slot roster under G-ACCT-4
(M0 `BD-016`, M1 `BD-042`). It is the domain-owned completeness proof, not a parallel FA manifest
(ADR-ACCT-25). The *native half* runs (1)–(5) against FA's `ExternalFeedManifest`
verification (`Incomplete` on missing or unexpected children, `Mismatch` on a changed detail commitment; an empty
manifest needs zero rows and no total cells; `fa-journal/…/manifest.rs:143–145,416–419@f32c64a6`,
`CheckedAtPinnedSource`), and
only after `OPEN-PROG-3` admits a manifest-capable pin. `f32c64a6` and `455fd0fd` are on diverged histories (neither
is an ancestor of the other), so that admission reruns the full KAT-AGG-16 roster at the new pin. Until then the
native half is `Ineligible`, its §39.8 state stays `SourceObserved`, and README or source reads earn zero credit.

At M1 `exit` (`WP-18/BD-042`, paired with `GATE-VERIFY-03` on the pinned build; narrow fallback KILL-FA-BRIDGE),
extend through the runtime module's normal command. Independently verify any `narrow:` `NotBookedInFA` scope;
keep the fold promotion held when its exact-cent sample is unqualified.
Register abort before send, after-persist/before-send restart, lost receipt after commit, unchanged and rotated
grants, duplicate delivery, changed bytes under the same key, wrong book/effect receipt, wrong branch and close
restart. Assert that a refused wrong-branch plan has no effect on its attempted coordinate and does not resolve
any ambiguous prior TRUNK send. Race a native invoice and a reviewed summary containing the same economic effect;
repeat with a second partition or generation while the first is unknown, and assert the second worker never starts.
A pre-send abort has 0 posts. Exact authorized recovery has 1 original post. All races and replays must have 0
duplicate effects, 0 unexplained cents and 0 close publications with unresolved slots. Check the one book-writer
fence and native timeout/reap under INT-AS-001. GATE-FA-01 requires every registered control on every admitted
target/build, including positive balanced summary with dimensions, deliberately wrong trial-balance receipt,
`KAT-AGG-19`'s local roster half (its native half only on an admitted manifest-capable pin), and the
`max_close_run_tasks = 16`
registry limit (E433). Observe 16 tasks in a bounded close fixture and a defined refusal for 17, or keep a larger
DAG as an explicit local Workpaper schedule. No FA package in any `fquarry` lock (INV-P7). Separately, §25's
`GATE-ACCT-03` (`AccountingPolicyOracle`, `KAT-AGG-17`, ADJ-E1-35) verifies that injecting a wrong-but-balanced
classification still passes FA bridge/fold parity while failing domain classification, and that applying a correct
journal to the wrong entity or period fails scope.

**DERIVATION (capacity planning).** The X7 synthetic confirmation sizing assumes 4,096 worlds × 2 book-months ×
68 posts/book-month = 557,056 posts. Its B8 planning rate of 0.118 s/post gives about 65,733 worker-seconds
before review, planning and verification overhead, versus a 43,200 CPU-s study budget in that sizing. This is
an assumption-based planning comparison, with no throughput claim for the pinned worker (X7 §2.1, E447,
ADJ-X7-2). Register a nonempty held sample of balance, freight, inventory, cutoff and review cases for the
pure-Rust fold versus FA. Require exact cents and roster agreement for every sampled case before promotion,
keeping `bridge_identity` distinct from §25 `business_classification` (`AccountingQualificationResult`, ADJ-E1-35).
Record measured per-call and end-to-end cost separately.

**TARGET.** M2–M3 stages GATE-ACCT-02 as a `capability` (`WP-26/BD-046`, fallback KILL-PROG-FA) for 2/2 held,
tenant-approved period closes. M4 stages GATE-FA-01 book admission as a separate `capability` (`WP-27/BD-047`,
paired with `GATE-VERIFY-03` on the FA book pin; fallback KILL-PROG-FA). Require pin and spike conformance, the two
held closes, independently witnessed authenticated review/recovery, release receipts and measured operating
budget. A narrowed M0 or M1 workpaper receipt proves only its own scope. GATE-AUTH-06 (§33) covers
the synthetic company exit independently of book admission. Only an independent verifier `Pass` qualifies the
claimed original scope. A narrowed exit receipt keeps the original gate verdict and only admits its own scope
(§§40.5, 45.1, ADJ-R1-2/3). The aggregate of all posted claims traces to matching receipts. Any unsupported
consolidation remains a separately scoped worksheet.

**KILL-FA-BRIDGE (BET-8, §25).** Freeze promotion on duplicate effects, unknown completeness, broken SoD,
failed conformance or misleading book claims. Fall back to the signed local outbox and Workpapers, with
`NotBookedInFA` for model outputs and scoped audit reads at the last verified FA cut. Restore only after
independent qualification at the exact pin and disposition of the affected slots.

### 39.8 OPEN, upstream asks and claim ceiling

Requests are routed through the owner. Priorities refer to the upstream dependency, with interim gates for
local use. Each row records its current `FaCapabilityEvidence` state (`SourceObserved`, `ApiReachable`,
`RuntimeWitnessed`, `Missing`; ADJ-E1-36) against `455fd0fd` (and notes `f32c64a6…` where diverged source exists).
Coordinate names with mining and forestry (B1 §6.2, B8 §6.3, R4 §3.13, ADJ-X7-1/8).

| Ask | Priority and acceptance evidence | Evidence state | Interim |
|---|---|---|---|
| UA-FA-1 | P1, ST/TONNE/KG and YD3/M3 with exact conversions | `Missing` at `455fd0fd` | Money and typed quantity workpapers |
| UA-FA-2 | P0, feed dimensions and measured encoded-byte preflight | Caps/ordinary `region` `SourceObserved`; feed dims & preflight `Missing` | Reviewed summaries and small feeds |
| UA-FA-3 | P0, paired eliminations with inventory profit and later release | `Missing` at `455fd0fd` | Lot-supported local worksheet |
| UA-FA-4 | P0, authenticated SoD/delegation and V34/V38 proof | Partial SoD `SourceObserved`; authenticated SoD & V34/V38 `Missing` | Isolated fixtures, Shadow source review |
| UA-FA-5 | P1, book/tax reasons, UOP/UOS supersession and recognition | `Missing` at `455fd0fd` | Local schedules and reviewed entries |
| UA-FA-6 | P0, rotation-safe lookup with effects, book and sequence | Cap-before-lookup `SourceObserved`; rotation-safe read `Missing` | Read reconciliation or `Unknown` |
| UA-FA-7 | P1, evidence kinds, dimensions, close and feed-batch controls | `manifest.rs` `SourceObserved` at `f32c64a6…` (`Missing` at `455fd0fd`); runtime `Missing` | Scoped Workpaper and bounded DAG |
| UA-FA-8 | P2, authority rounding and dollar-value LIFO pool law | `Missing` at `455fd0fd` | §25 pack and bounded adjustments |

UA-FA-1 needs exact within-dimension laws (one short ton = `90718474/100000 kg`, one cubic yard =
`0.764554857984 m³`, B1 §6.2, R4 §3.13). A wet/dry or density conversion belongs to independently qualified
§9/§25 evidence. UA-FA-6 is the recovery acceptance test for a lost acknowledgment across grant rotation.
UA-FA-4 asks for independent wall/CPU time, latency by book size, reviewed batch sizes and replay parity
(R4 §3.13, B8 §6.3). A claim about the runtime budget needs an actual target, build and workload.

- **OPEN-ACCT-1** (§25). Controller and bridge lead, M0/M1/M4. Verify pin and workflow, including signed
  receipt and current grant behavior. Default to the fold and reviewed drafts.
- **OPEN-CORE-1** (§9). Core and FA bridge leads, M1. Pin unit scale/rounding and test exact tie-out with
  the normal public route. Default to original typed amounts and refusal of unmatched conversion (§9).
- **OPEN-ACCT-21.** Controller and upstream maintainer, M1 spike and before M4. Demonstrate full rotation-safe
  recovery with current read scope and definition of a definitive no-effect witness. Default to `Unknown`,
  fenced successor and incomplete close when the receipt/effects cannot be verified.
- **OPEN-AUTH-5** (§33) and **OPEN-ACCT-2** (§25) govern operator and company admission. Controller and tenant
  reviewer, M2–M3 evidence and M4 release. Default to the qualified private read projection and workpapers.
- **OPEN-PROG-3** (§44, ADJ-E1-38). Owner, M0, default bundle archive: push `455fd0fd…` or qualify an explicit
  reachable commit (including evaluating `f32c64a6…` `manifest.rs` under `ADR-ACCT-25`), or ship the pinned
  commit as a `PlanEvidenceBundle` archive verified under `GATE-VERIFY-04`.

**Claim ceiling.** A verified receipt answers which money effect was booked at the named cut. Physical
coverage, domain classification (`GATE-ACCT-03`), independent audit and tax filing each require their own
evidence and authority. A model scenario score, workpaper and reviewed draft keep their original status
throughout export and replay.

```PART-REGISTERS
ADR-SUB-01 | Assign a verified posture per foundation use | §35.3
ADR-SUB-02 | Create independently resolved closures on demand | §35.3
ADR-RT-01 | Confine Cx to the runtime supervisor | §35.3
ADR-SUB-03 | Target stable and isolate nightly reference dependencies | §35.3
INV-SUB-1 | Require wire-only crossings and isolate skewed dependencies | §35.5
INV-SUB-4 | Resolve every pin through a reachable commit or PlanEvidenceBundle archive with EvidenceStatus | §35.5
INV-RT-1 | One runtime ID per main target and pure domain kernels | §35.5
G-SUB-1 | Check exact graph, feature union, use site, pin reachability, runner receipt and evidence | §35.5
G-RT-1 | Resolve cancellation, worker loss and local-model broker confinement through durable identity and reap evidence | §35.5
FQUARRY-REF-530 | Runtime graph or witness verification fails, exit 8 | §35.6
FQUARRY-REF-531 | Optional closure or worker unavailable before dispatch, exit 4 | §35.6
FQUARRY-REF-532 | Worker spawn or I/O failure, or deadline or cancellation abort, proven before effect, exit 5 | §35.6
FQUARRY-REF-535 | Local model worker broker, endpoint or canary breach, exit 7 (rider failures use 269) | §35.6
GATE-SUB-STABLE-01 | Witness two native stable slim-plus-process builds with a separate fallback record | §35.7
GATE-STACK-USE-01 | Admit Consume rows only with build and behavioral evidence | §35.7
INT-AS-001 | Prove normal-route Cx use, single effect through retry, native timeout and reap | §35.7
INT-NUM-001 | Compare stable kernels with pinned oracles and record 1/4/16-thread parity | §35.7
KILL-SUB-RUNTIME | Failed runtime witness falls back to scoped std supervision | §35.7
OPEN-SUB-1 | Qualify stable profile and live activation on both native targets | §35.8
OPEN-SUB-2 | Qualify isolated adapter releases and optional executor feature unions | §35.8
ADR-SCOPE-01 | Design module boundaries first and split on approved consumer need | §36.3
ADR-SCOPE-02 | Lock package and verb allowlists to the current milestone | §36.3
ADR-SCOPE-03 | Close gates on independently reproduced evidence | §36.3
ADR-SCOPE-04 | Build admission artifacts from clean immutable inputs from M0 and type independence | §36.3
INV-SCOPE-1 | Enforce milestone package counts, identities, activation and zero GitHub Actions workflows | §36.5
INV-SCOPE-2 | Fail release on missing real inputs, unclean build inputs or independent gate proof | §36.5
G-SCOPE-1 | Check active scope, graph, clean build manifest, runner and generated verbs against the allowlist | §36.5
G-SCOPE-2 | Check delivery and lock parity, independence claims and rerun controls independently | §36.5
FQUARRY-REF-533 | Route or integration unavailable at active milestone, exit 4 | §36.6
FQUARRY-REF-534 | Active scope fails allowlist, clean-build or evidence verification, exit 8 | §36.6
GATE-SCOPE-01 | Verify M0/M1 crate caps, clean build inputs, zero GitHub Actions, independence and verb scope | §36.7
KILL-SCOPE-1 | Freeze offending route and return to qualified wedge scope | §36.7
OPEN-SCOPE-1 | Bind initial allowlist and independent release verifier | §36.8
OPEN-SCOPE-2 | Name an admitted consumer and parity proof for each split | §36.8
ADR-SUB-04 | Lift full leaf-file closures with rights, provenance and parity | §37.3
FMT-AGGDB-1 | Linked v3 material and v1 constitutive bundle with full use receipts | §37.4
INV-SUB-2 | Bind pack bytes, source, selectors, cut and rights | §37.5
INV-SUB-3 | Requalify lifts and reader parity on relevant drift | §37.5
FQUARRY-REF-204 | Numeric CoTE request before unit confirmation, exit 3 | §37.6
FQUARRY-REF-210 | Unsupported matdb colour promotion, exit 3 | §37.6
GATE-MATDB-01 | One lawful positive dual pack and five negative readback cases before bulk authoring | §37.7
GATE-FSIM-DRIFT | Verify lift closure, compiler semantics and parity on pin change and quarterly | §37.7
UA-FSIM-1 | Native precision profile and typed aggregate test context | §37.8
UA-FSIM-2 | Lawful aggregates namespace, machine-readable rights and compiled feeder card | §37.8
UA-FSIM-3 | Crushing work-index and size-partition law keys with oracle cases | §37.8
UA-FSIM-4 | Typed anchored-source receipts, full digests and parameter uncertainty | §37.8
OPEN-MATDB-1 | Verify TxDOT CoTE units before any numeric interpretation | §37.8
OPEN-SUB-3 | Qualify the first owner-routed upstream feeder | §37.8
ADR-ACCT-21 | Score the pure-Rust fold with NotBookedInFA, sampled FA parity and separate domain oracle | §39.3
ADR-ACCT-22 | Fence a reviewed immutable posting slot per book effect | §39.3
ADR-ACCT-23 | Send exact money and reviewed evidence across the FA worker boundary | §39.3
ADR-ACCT-24 | Stage M0 pin, M1 spike, M2–M3 Shadow and M4 book admission | §39.3
ADR-ACCT-25 | Evaluate FA native population manifest under a qualified pin before building an outer protocol | §39.3
FMT-FAINTENT-1 | Scoped FA intent, slot identity, exact money and source-root binding | §39.4
INV-ACCT-3 | Freeze bytes, key, grant and route through recovery | §39.5
INV-ACCT-4 | Require a matching verified FA receipt and block close on unknown outcome | §39.5
G-ACCT-3 | Verify feed, review, plan, capability and result before book status | §39.5
G-ACCT-4 | Verify complete expected close effects, population manifest and supported dimensions | §39.5
FQUARRY-REF-501 | FA caller input or usage failure, exit 2 | §39.6
FQUARRY-REF-502 | FA accounting-law or feed-limit refusal, exit 3 | §39.6
FQUARRY-REF-503 | Book or worker unavailable before effect, exit 4 | §39.6
FQUARRY-REF-504 | FA foundation failure before possible effect, exit 5 | §39.6
FQUARRY-REF-505 | Definite FA stale plan or intent conflict, exit 6 | §39.6
FQUARRY-REF-506 | FA review, grant, period or SoD block, exit 7 | §39.6
FQUARRY-REF-507 | FA pin, schema, manifest or receipt verification failure, exit 8 | §39.6
FQUARRY-REF-508 | FA posting outcome unknown, reconcile original slot, exit 9 | §39.6
KAT-AGG-16 | Measure pinned feed caps, dimensions, SoD, exact retry and rotated-grant recovery | §39.7
KAT-AGG-19 | FA population manifest missing/unexpected child batch, zero-roster, byte tamper and source-truth split | §39.7
GATE-FA-01 | Pinned KAT and native bridge conformance with complete book-effect coverage | §39.7
KILL-FA-BRIDGE | Freeze receipt claims on failed conformance and preserve signed outbox and workpapers | §39.7
UA-FA-1 | Register aggregate quantity units and exact within-dimension conversions | §39.8
UA-FA-2 | Expose registered feed dimensions and encoded-byte preflight | §39.8
UA-FA-3 | Post paired eliminations including unrealized inventory margin and release | §39.8
UA-FA-4 | Authenticate separation of duties and witness V34/V38 operability | §39.8
UA-FA-5 | Add book and tax reason registry, UOP/UOS revision and recognition | §39.8
UA-FA-6 | Recover a posted outcome across grant rotation with read-side evidence | §39.8
UA-FA-7 | Extend evidence kinds, dimensional registry and close/batch controls | §39.8
UA-FA-8 | Add authority rounding and dollar-value LIFO pool law | §39.8
OPEN-ACCT-21 | Qualify definitive receipt/no-effect lookup after grant rotation | §39.8
```
