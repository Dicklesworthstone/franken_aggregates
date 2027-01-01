# CONTRACT — `xtask` (`crates/xtask`)

Status: scaffolded at BD-001.01 / BD-001.02 (WP-01, M0). Not `Implemented` in the plan §0.4 sense until
GATE-SCOPE-01 and GATE-STACK-USE-01 carry independent `fquarry-verify` `Pass` verdicts at BD-066/BD-067/BD-068.

## Purpose and Scope

`xtask` lives in the `main` closure and is excluded from the counted package ceiling (7 main packages at M0,
12 at M1; plan §36.4, INV-SCOPE-1). It owns workspace graph and scope enforcement, registry code generation,
lift checks, matdb-pack parity, and gate-record helpers.

Per Lesson L18 (`COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md` §7.2), every `xtask` subcommand is registered in
the in-tree command allowlist (`crates/xtask/src/allowlist.rs`) with an owning bead, consumer, and kill criterion.
Unregistered subcommands are refused with exit code 2 (`FQUARRY-REF-492`).

## Registered Subcommands

| Subcommand | Owner | Consumer | Gate | Kill / Retirement Criterion |
|---|---|---|---|---|
| `check-allowlist` | BD-001.01 (WP-01) | BD-001, BD-067, BD-064, verification runner | GATE-SCOPE-01 | Retire only if superseded by an admitted verifier-native scope checker with parity receipts. |
| `check-stack-use` | BD-001.02 (WP-01) | BD-001, BD-066, BD-057, BD-067, verification runner | GATE-STACK-USE-01 | Retire only if superseded by an admitted verifier-native stack-lock checker with parity receipts. |
| `e2e-log` | WP-02/BD-017 | BD-017, non-bootstrap `tests/e2e/bd-*.sh`, BD-013, BD-068 | `GATE-VERIFY-01` | Retire only if superseded by a first-class `fquarry` subcommand emitting byte-identical §40.3 hash-linked step logs. |
| `forecast-day1` | BD-048 (WP-09) | BD-048, BD-020, BD-068 | GATE-FCST-01 | Retire once `fquarry-ledger::forecast_registry` (BD-008/BD-020) supersedes the standalone Day-1 tape writer with a byte-identical parity receipt. |
| `time-witness` | BD-048.01 (WP-09) | BD-048, BD-020, the witness service on the mirror host | GATE-FCST-01 | Retire once another service signs commitments and first prints with proofs that `fquarry forecast` accepts. |
| `check-rider` | BD-019.01 (WP-08) | BD-019.01, BD-019, BD-013, BD-068, verification runner | GATE-LIC-01 | Retire only if superseded by an admitted verifier-native rider checker with parity receipts. |
| `gen-refusals` | BD-007 (WP-02) | BD-007, BD-009, BD-010, BD-019, BD-024, BD-067 | GATE-CORE-01 | Retire only if superseded by a verified registry compiler producing byte-identical `fquarry-core::refusal::generated` tables with parity receipts. |
| `gen-verbs` | BD-002 (WP-01) | BD-002, BD-024.03, BD-067, the `fquarry` command table | GATE-SCOPE-01 | Retire only if superseded by a verified registry compiler producing a byte-identical `fquarry-cli::registry::generated` table with parity receipts. |
| `registry-check` | BD-007 (WP-02) | BD-007, BD-024, BD-067, verification runner | GATE-CORE-01 | Retire only if superseded by an admitted verifier-native registry validator enforcing all App. H.1 / App. I controls with parity receipts. |

Later beads add and register their own subcommands in `crates/xtask/src/allowlist.rs` and this table:
- `check-lifts`, `check-lift-drift` (BD-026)

---

## Contract Section: `xtask check-allowlist`

### Inputs

- Repository root (`--root <path>`, default `.`) containing root `Cargo.toml`, `rust-toolchain.toml`,
  `registries/scope.toml`, optional separate closures (`ingest/`, `mcp/`, `oracle/`), and optional live or
  fixture inventories (`registries/verbs.toml`, `registries/refusals.toml`, feature manifests, generated-source
  manifests, route/alias inventories, independence receipts, and oracle boundary inputs).
- Mode flags:
  - Default (bootstrap ceiling mode): enforces no package outside the active milestone scope, package count
    ceilings, dependency-direction and INV-SUB-1 banned-edge rules, feature-manifest rules, zero
    `.github/workflows` paths, `CleanBuildManifest` capture, and runner identity.
  - `--milestone <M0..M4>`: additionally enforces exact membership (every package required by the milestone
    scope is present in its closure) and non-empty `required_exit_stages` matching `--stage-registry <path>`
    when supplied.
  - `--control <id>` / `--controls-dir <path>` / `--run-controls`: evaluates one frozen GATE-SCOPE-01 control
    (`P1`, `N1`..`N12`) or the entire 1 + 12 frozen control suite and emits one `ScopeCheckEvidence` per control.
  - `--runner-kind <rch|dsr>` and `--runner-host <host>`: binds the `RunnerReceipt` (`RchWorker` or `DsrHost`,
    `clean_input_manifest: null` inside `CleanBuildManifest`, §40.5).
  - `--output <path>` / `--manifest-out <path>`: writes canonical JSON `ScopeCheckEvidence` and/or
    `CleanBuildManifest`.

### Outputs

- Canonical UTF-8 JSON (RFC 8785 JCS key order, compact, deterministic BLAKE3-256 digests) on stdout (and
  optionally to `--output`):
  - On pass (exit `0`): `ScopeCheckEvidence` (§36.4) carrying `scope`, `target`, `build_manifest`
    (`CleanBuildManifest` with `runner.clean_input_manifest = null`), `passed`, `attempted`, `required`,
    `controls`, `route_inventory`, and `independence` (`Custody`/`Recomputation` only when self-run; never
    asserts `Implementation` or `EmpiricalMeasurement` from UID alone).
  - On scope violation (exit `8`): structured refusal envelope carrying `FQUARRY-REF-534`, exit `8`,
    next action `fquarry doctor --json`, violation list, and the `ScopeCheckEvidence` payload.
  - On CLI usage error (exit `2`): structured refusal carrying `FQUARRY-REF-492`, exit `2`, next action
    `fquarry robot-docs tour`.
  - Exit code `1` is never emitted.

### Invariants Enforced

- **INV-SCOPE-1**: exact milestone membership and count ceiling (7 counted `main` packages at M0, 12 at M1,
  excluding `xtask`; ≤ 2 `ingest` packages through M1); zero `.github/workflows` paths at any depth; no
  out-of-milestone active routes or aliases.
- **INV-SCOPE-2**: clean immutable `CleanBuildManifest` covering source tree, generated sources, allowlisted
  environment, build scripts and proc macros, toolchain, lock checksums, feature union, and runner receipt;
  ambient non-allowlisted build env vars and mutated untracked generated sources fail or change the manifest
  digest; independence claims are typed and a UID-only rerun claiming `Implementation` or `EmpiricalMeasurement`
  is refused.
- **INV-SUB-1**: `main` carries no `franken_accounting`/`fa`, linked `frankensim`, or `fsqlite` dependency;
  `fquarry-wire` carries no `fquarry-core`, `fquarry-runtime`, or domain/driver edge; no back-edges against
  `drivers -> domain -> core -> wire`.
- **G-SCOPE-1 & G-SCOPE-2**: registry vs generated projections, active parser/alias/remedy parse checks,
  silent stand-in detection, and independent boundary oracle verification (Control 12, ADJ-E1-41).

### Refusals

| Code | Exit | Trigger | Next Action |
|---|---:|---|---|
| `FQUARRY-REF-534` | 8 | Active scope diverges from allowlist, clean build, runner, controls, or evidence | `fquarry doctor --json` |
| `FQUARRY-REF-492` | 2 | Invalid CLI invocation or unregistered `xtask` subcommand | `fquarry robot-docs tour` |

### What `xtask check-allowlist` Does Not Claim

- A producer run of `xtask check-allowlist` produces `ScopeCheckEvidence` only and at most `PassSelfVerified`;
  it never issues a qualifying GATE-SCOPE-01 `Pass` verdict (only `fquarry-verify` on an independent rerun does,
  ADR-SCOPE-03, INV-VERIFY-1).
- Crate membership and allowlist enforcement do not certify sealed custody (`GATE-SEAL-01`), accounting policy
  (`KAT-AGG-17`), or operational skill (`GATE-GYM-*`).
- A passing bootstrap check on an incomplete tree does not claim exact M0 membership (`--milestone M0` at
  BD-067 checks exact membership on the finished tree).

---

## Contract Section: `xtask check-stack-use`

### Inputs

- Repository root (`--root <path>`, default `.`) containing `franken-stack.lock` (or `--lock <path>`),
  root `Cargo.toml`, `rust-toolchain.toml`, optional `Cargo.lock`, and `crates/fquarry-runtime`.
- Graph resolution input:
  - `--metadata-json <path>`: real `cargo metadata --format-version 1 --filter-platform <triple>` JSON
    output for `--target <triple>` (`aarch64-apple-darwin` or `x86_64-unknown-linux-gnu`); or
  - Default offline workspace extraction from `Cargo.toml`/`Cargo.lock` (expanding `asupersync` v0.7.0
    `slim-runtime-profile` to `runtime-core` + `native-runtime`, E508).
- Runner & mode flags:
  - `--runner-kind <rch|dsr|RchWorker|DsrHost>` and `--runner-host <host>` (binds `RunnerReceipt`,
    never hosted CI, zero `.github/workflows` paths).
  - `--candidate-receipt --build-status <succeeded|failed:<reason>|pending:<why>>`: assembles a
    canonical `CandidateBuildReceipt` for `BD-066` with `admitted: false`, pairing `CleanBuildManifest`
    and `TargetGraph` (fails closed with `FQUARRY-REF-530` if the stack check has any violation).
  - `--control <NC1..NC6>` / `--controls-dir <path>` / `--run-controls`: executes one or all six frozen
    `BD-001.02` negative controls (`NC1_transitive_sqlite`, `NC2_duplicate_asupersync`,
    `NC3_short_or_head_commit`, `NC4_unreachable_checked_pin`, `NC5_fsqlite_in_main`,
    `NC6_feature_union_digest_drift`).
  - `--allow-fallback-nightly`: permits `nightly-2026-08-31` in `rust-toolchain.toml` per ADR-SUB-03
    only when explicitly opted in.
  - `--witness-answer <file> --witness-log <file>`: writes the `RuntimeWitness` of one intake. The answer must
    report one newly committed effect on a live `Cx`, `e2e-log run` must have observed every record of the step
    log, one of them must name the answer's digest, and the live graph must resolve the asupersync version that
    ran. The receipt id is a digest of all the other fields.
  - `--check-witness <file>`: refuses (`FQUARRY-REF-530`, exit 8) a witness whose target, graph, lock, toolchain
    or runtime package differs from the live graph, or whose receipt id is not its own. The id reveals a changed
    field; it does not show who wrote the witness.
  - `--admit-input <json>`: judges GATE-SUB-STABLE-01 and GATE-STACK-USE-01 over a `LiveStackAdmissionInput`
    (`BD-066`) and the graphs of `--root`. A Consume row is admitted when its consumer depends on exactly the pinned
    release in the live graph of its closure, the row's `source_digest` is that package's checksum in the live
    `Cargo.lock`, and a run stands behind it: for `asupersync` a witness that GATE-SUB-STABLE-01 matched, for any
    other crate the cited `step:<record digest>` of a supplied log. `e2e-log run`
    must have observed every step of that log, the cited one must have exited 0, and both kinds of run must name the
    live `Cargo.lock`. A Required row without this blocks the gate (`FQUARRY-REF-530`, exit 8); an Optional one stays
    a candidate. No-claim: that the cited command goes through the crate is not computed, so each decision shows it.
  - `--output <path>`: writes canonical UTF-8 JSON to disk in addition to stdout.

### Outputs

- Canonical UTF-8 JSON (RFC 8785 JCS key order, deterministic BLAKE3-256 digests) on stdout:
  - On pass (exit `0`): `StackCheckReport` carrying `verdict: PassSelfVerified`, `admission_state`
    (`CandidateOnly` while any `admission_witness` is `None`), `lock_digest`, `target_graphs`
    (`TargetGraph` with `target`, `toolchain`, `runner`, `lock_digest`, `graph_digest`,
    `runtime_package_ids`, `feature_union`, `feature_union_digest`, `exceptions`), and empty `violations`.
  - In `--candidate-receipt` mode: emits `CandidateBuildReport` wrapping `CandidateBuildReceipt`
    (`target`, `profile`, `toolchain`, `runner` with `clean_input_manifest = Some(digest(build_manifest))`,
    `build_manifest` with `runner.clean_input_manifest = None`, `target_graph`, `status`, and
    `admitted: false`). Exits `0` (`PassSelfVerified`) ONLY when `status == Succeeded`; any `Failed`
    or `PendingRunnerBuild` status exits `8` with `FQUARRY-REF-530` and an explicit typed violation
    (`CandidateBuildFailed` / `CandidateBuildPending`) so failed or unmet builds never pass silently.
  - On violation (exit `8`): structured refusal carrying `FQUARRY-REF-530`, exit `8`, next action
    `fquarry doctor --json`, and the typed `violations` list.
  - On CLI usage error (exit `2`): structured refusal carrying `FQUARRY-REF-492`, exit `2`, next action
    `fquarry robot-docs tour`.
  - Exit code `1` is never emitted.

### Invariants Enforced

- **INV-SUB-1**: `main` carries zero `franken_accounting`/`fa`, linked `FrankenSim`, or `fsqlite` edges;
  `frankensearch` and `frankengraphdb` are refused in every closure.
- **INV-SUB-4**: every `StackUseRecord` carries a full 40-hex commit or exact `=X.Y.Z` pin (never a short
  SHA or `HEAD`), an explicit §40.5 four-variant `EvidenceStatus` mirror (`CheckedAtPinnedSource`,
  `ObservedWorkingTree`, `ReportedInCompanion`, `NotReproducedHere`; any other variant refused), and
  pin reachability via a remote locator or `SourcePin.archive_bundle` before `CheckedAtPinnedSource` is
  accepted. `plan_evidence_bundle` stays `None` until `BD-057`.
- **INV-RT-1**: `main` resolves exactly one `asupersync` package ID per target; banned `asupersync`
  features (`sqlite`, `service-protocols`, `simd-intrinsics`, `nightly-outcome-try`, `default`,
  `full-runtime`, `ci-cross-platform`) are refused anywhere in the resolved `main` feature union.
- **G-SUB-1**: `graph_digest` and `feature_union_digest` are pure canonical functions invariant under
  manifest/node/feature reordering; recorded `TargetGraph` feature-union digests in `franken-stack.lock`
  must match the resolved graph; runner identity must be `rch`/`dsr` with zero `.github/workflows` paths.

### Refusals

| Code | Exit | Trigger | Next Action |
|---|---:|---|---|
| `FQUARRY-REF-530` | 8 | Lock schema, pin reachability, feature union, duplicate runtime ID, banned edge, digest drift, or runner check fails | `fquarry doctor --json` |
| `FQUARRY-REF-492` | 2 | Invalid CLI flags or unregistered `xtask` subcommand | `fquarry robot-docs tour` |

### What `xtask check-stack-use` Does Not Claim

- Produces candidate graph/build evidence and at most `PassSelfVerified` (`CandidateOnly` while
  `admission_witness` is `None`); never claims `GATE-SUB-STABLE-01`, `GATE-STACK-USE-01`, or
  `INT-AS-001` admission (`BD-066` decides admission after `BD-010`/`BD-011`).
- Offline workspace extraction does not substitute for live native candidate builds on both
  `aarch64-apple-darwin` and `x86_64-unknown-linux-gnu` through `rch`.
- Does not verify `PlanEvidenceBundle` archive assembly (`BD-057` / `GATE-VERIFY-04`) or independent
  verifier custody (`fquarry-verify`, `BD-013`).

---

## Contract Section: `registries/refusals.toml`, `xtask gen-refusals`, and `xtask registry-check`

Status: implemented at BD-007 (WP-02, M0); producer verification is `PassSelfVerified` until `fquarry-verify`
(BD-013) emits an independent verifier receipt (ADJ-R1-3, Lesson L5).

### Inputs

- `registries/refusals.toml` (`schema_version = "fquarry.refusals.v1"`, `edition`, `[[refusals]]` rows covering all
  143 App. I.3 `FQUARRY-REF-*` codes; App. H.1, App. I). Loaded strictly through
  `fquarry_core::registry::load_refusals_registry_str` (zero duplicate keys, zero duplicate tables, zero unknown
  fields, exact `schema_version`, canonical `RegistryCutRef` BLAKE3-256 over RFC 8785 JCS).
- Row keys: `code`, `statement`, `defined_in`, `kind`, `exit`, `retry`, `remedy`, `remedy_route`, `remedy_scope`,
  `remedy_min_milestone`, `remedy_args` (`"PLACEHOLDER|KEY|ARG_TYPE"` in left-to-right token order), `docs`.
- CLI flags:
  - `xtask gen-refusals [--root <dir>] [--registry <path>] [--out <path>] [--check] [--output <path>] [--json]`
  - `xtask registry-check [--root <dir>] [--registry <path>] [--run-controls | --control <NC1..NC5>] [--output <path>] [--json]`

### Outputs

- `crates/fquarry-core/src/refusal/generated.rs` (tracked in `CleanBuildManifest.generated_sources` and checked for
  byte-drift by `xtask gen-refusals --check` and `xtask check-allowlist`):
  - `REFUSAL_REGISTRY_SCHEMA_VERSION`, `REFUSAL_REGISTRY_EDITION`, `REFUSAL_REGISTRY_CANONICAL_DIGEST`
    (byte-identical to `RegistryCutRef.content_digest`), `REFUSAL_CODE_COUNT` (`143`);
  - `RemedyMilestone` (`= crate::registry::ScopeMilestone`), `RemedyArgType` (typed slots only; free text
    unrepresentable), `RemedyArgSpec`, `RefusalSpec`, and `RefusalCode` (`#[repr(u16)]` with `ALL`, `SPECS`,
    `as_u16`, `as_str`, `spec`, `kind`, `exit`, `status`, `retry`, `remedy`, `remedy_route`, `remedy_scope`,
    `remedy_min_milestone`, `remedy_args`, `docs`, `from_code_str`, `from_u16`, `Display`, `Serialize`/`Deserialize`).
- Canonical RFC 8785 JCS JSON reports on stdout (`GenRefusalsReport`, `RegistryCheckReport`,
  `NegativeControlOutcome`, `NegativeControlSuiteReport`) carrying `verdict: "pass_self_verified"` on pass.

### Invariants & Five Negative Controls Enforced

1. **`NC1_exit_1` (`forbidden_exit_code`)**: exit `1` (or any exit outside `2..=9`) is refused (§12.4, App. I.1).
2. **`NC2_duplicate_code` (`duplicate_code`)**: duplicate `FQUARRY-REF-nnn` codes are refused.
3. **`NC3_code_outside_block` (`code_outside_block`)**: every numeric code must lie inside its App. I.2 block and
   match its block-to-`RefusalKind` mapping (`100..=199` `domain_law`, `200..=249` `evidence`, `250..=299`
   `data_lane`, `300..=399` `authority`, `400..=489` `claim_limit`, `492` `usage`, `490..=499` other
   `wire_validation`, `500..=599` `integration`, `600..=699` `gym`, `700..=799` `competition_wall`, `800..=899`
   `plant_and_quality`).
4. **`NC4_exit9_non_read_remedy` (`invalid_exit9_remedy`)**: exit-9 rows must carry `reconcile_original_identity`,
   a read-only scope, and the exact owning read-side status query on the original identity (`310` ->
   `fquarry action status --occurrence ID`, `508` -> `fquarry acct reconcile --slot ID --json`, `606` ->
   `fquarry gym confirm status --request ID`; §12.5, INV-SURF-3).
5. **`NC5_free_text_in_remedy_argv` (`free_text_remedy_interpolation`)**: shell metacharacters, untrusted template
   braces, undeclared placeholders, and free-text argument types/keys are refused (§34.4).
6. **Byte stability (App. H.1)**: two regenerations produce identical source bytes and identical BLAKE3 digests.
7. **INV-SURF-11 integration in `xtask check-allowlist`**: when `registries/refusals.toml` carries `schema_version`,
   `check-allowlist` validates the registry, validates remedies whose route is active and wired at the active
   milestone, validates the `fquarry robot-docs refusal <code>` fallback for unbound/later routes, and checks
   `crates/fquarry-core/src/refusal/generated.rs` byte-drift.
8. **Mirror rosters (BD-019.07, `roster_agreement`)**: `registry-check` also reads the rosters that
   `[roster_agreement]` in `registries/dialects.toml` pins. Each still has its pinned SHA-256. Every entry either
   has exactly one registered dialect or is listed once as `not_tabular` with a reason, never both, and an entry
   without a file is exactly one that the roster has as `Unavailable`. The report counts both kinds. Every
   disagreement is a violation of kind `RosterDisagreement` that names the entry.

### Refusals

| Code | Exit | Trigger | Next Action |
|---|---:|---|---|
| `FQUARRY-REF-534` | 8 | Registry load error, negative-control violation, drift on `--check`, roster disagreement, or unreadable file | `fquarry doctor --json` |
| `FQUARRY-REF-492` | 2 | Invalid CLI flag or unknown negative control ID | `fquarry robot-docs tour` |

### What `xtask gen-refusals` and `xtask registry-check` Do Not Claim

- Producer runs report `pass_self_verified` (`PassSelfVerified`) and never close BD-007 without an independent
  `fquarry-verify` receipt (ADJ-R1-3, Lesson L5).
- Static template validation does not replace BD-024.03's runtime `G-NEXT-1` verification of rendered remedies
  against live receiving parsers across all milestones.

---

## Contract Section: `xtask gen-verbs` (BD-002)

- **Input:** `registries/verbs.toml` and `registries/scope.toml` below `--root`, or the files of `--registry` and
  `--scope`.
- **Output:** `crates/fquarry-cli/src/registry/generated.rs`, or `--out`. `--check` writes nothing and compares. One
  canonical JSON line reports the status (`written`, `up_to_date`, `drift`, `missing`), the counts, the bound ids
  without a row, and the BLAKE3 digests of both inputs, of the effective view, and of the table.
- **Byte stability:** the text depends on the two files only. No time, folder, locale, hash seed or row order enters it.
- `check-allowlist` makes the same comparison and reports a difference as `MutatedUntrackedGeneratedSource`.

| Code | Exit | When |
|---|---:|---|
| `FQUARRY-REF-534` | 8 | `--check` finds another table or none; the registries are invalid |
| `FQUARRY-REF-235` | 5 | a file cannot be read or written |
| `FQUARRY-REF-492` | 2 | an unknown flag or a flag without its value |

- **No claim:** the command shows that the table belongs to the registries. That the roster is the one of plan §34.7
  is what `tests/gen_verbs.rs` checks, and that the commands work is GATE-SURF-01.

---

## Contract Section: `xtask slices` (BD-054)

Status: producer runs are `PassSelfVerified`; a slice closes only on an independent `fquarry-verify` receipt.

- `xtask slices [--root <dir>] [--store <dir> --receipt <sha256>] [--slice <ID> | --negative <name>] [--output <path>]`
  runs INT-SLICE-001 to 005 and prints one record per slice: its links in order, its first failing link, the
  digest of its result and whether its data are synthetic.
- INT-SLICE-001 (BD-019.07) runs on one captured file: the USGS report on crushed stone for 2026 Q2, in a store
  that `fquarry-ingest adopt` wrote, named by its mirror receipt. It checks the file, the terms and the rows
  against the recorded digests and takes the licence from `registries/sources.toml`. It claims the crushed stone
  that producers in Texas sold or used in that quarter, in metric tons, which the page prints in thousands. The
  USGS calls the figure an estimate, and the claim says so.
- The capture time is the as-of time. First availability and completeness stay `Unknown`, because the mirror's
  own clock proves neither.
- Without a capture the slice fails at `mirror-cas-store` with FQUARRY-REF-267 (exit 8). A changed or missing
  file refuses in the same way, and an invented record with FQUARRY-REF-259 (exit 8). Nothing stands in for the
  capture, and the other four slices keep their own verdicts.
- `slices::write_invented_record` writes an invented report on two states, labelled `SyntheticFixture`, for the
  negative controls. Slices 002 to 005 run on worlds built into the program and are always `synthetic: true`.
- In INT-SLICE-002 each link takes its mass from the one before it: the slate goes into a lot that holds 75.00 st,
  and one load takes the same mass out again. `slices::run_parcel_to_cash` runs the links on another parcel.
- INT-SLICE-003 reads its tickets and the correction back from the ledger, each correction as a revision that
  supersedes the one before it.
- In INT-SLICE-003 two tickets that may be one load get no total: `fquarry-core` gives the bounds of their sum, one
  ticket to both, with exit 4 and a `DegradeReason`. A ticket counted twice is refused with FQUARRY-REF-101 (exit 3).
- For the verifier each slice is a gate of its own. `tests/e2e/bd-054.sh` runs the five, and the verifier reruns the
  example `int_slices_case`, which reports the values that the links of a slice hand on.
- GATE-VERIFY-02 (BD-014) reads a tree's plan, stage designs, power register and MOR_CASE.md with the verifier's own
  lint: the example `plan_lint_case`. Each control changes one passage and must give that one defect. The case
  reports the change, and `tests/e2e/bd-014.sh` puts it before `tools/oc/plan_lint.py` as well. The two lints agree on
  what the plan's stages and FACTs name; neither shows that a named design or anchor supports its claim.
- GATE-SUB-STABLE-01 and GATE-STACK-USE-01 (BD-066) judge one folder of evidence, which `tests/e2e/bd-066.sh evidence`
  fills from the native run of each target. The example `stack_admission_case` holds it against the locks and graphs of
  the tree under test and plants one fault per control. It starts no program, so what a native run did is known only
  from that run's observed step log.

---

## Contract Section: `capture_audit` (BD-018, GATE-DATA-02)

Status: for the verifier, through the example `data_02_case`. `tests/e2e/bd-018.sh` runs the stage.

- Inputs: the frozen roster and its recorded SHA-256, one run manifest of the mirror, its receipts, the terms
  receipts, the report of the mirror's own audit, and the size and SHA-256 of every admitted file and terms page.
  `tests/e2e/lib/capture_evidence.py export` writes them on the mirror host.
- Output: a status and a receipt for each endpoint of the roster, and two figures: attempts per entry, and usable
  files per entry. An endpoint that gave no file keeps its reason, and its lane stays held.
- A capture passes only if every endpoint has exactly one receipt, the run saw a live file, an archive substitute, a
  timeout and an HTTP 200 without the data, and the mirror's audit counts the same.
- Refusals, all with exit 8:
  - FQUARRY-REF-233: a receipt is missing, doubled or for an endpoint off the roster, or a count differs;
  - FQUARRY-REF-267: a digest, size, address or terms page is not what the receipt says;
  - FQUARRY-REF-491: a document has another form. Every unknown field is refused, so no captured text comes along.
- It does not claim to have read a captured file, or that the host's clock was right.

---

## Contract Section: `xtask time-witness first-print` (BD-048)

Status: a producer's own step. `fquarry forecast resolve` checks its output again before it closes a row.

- It signs that one forecast row's outcome is the first figure that the publisher printed. The inputs are the
  frozen roster, the row's commitment, the manifests of two mirror runs, the time evidence of all three, the public
  log and the store that `fquarry-ingest adopt` wrote.
- For every row the log must show the forecast before the earlier run, both runs must be runs of the mirror, not
  backfills, and the later one comes at most 7 runs after the earlier one. Fetches fail: in runs 2 to 11 of December
  2026 the USGS list page, asked once in each of the 9 full ones, gave no answer in 5. If every run failed at that rate
  by itself, 7 failures in a row would have a chance of (5/9)^7 = 1.6 %. The mirror has asked twice since then. A
  longer wait would give the publisher more time to replace a figure unseen.
- For a row about one month it signs only if all of these hold:
  - the later run names the earlier one as its predecessor, or the manifests of all runs between them are given
    (`--missed-run`, once for each) and link the two by their digests;
  - none of the runs between them got the file: each names no receipt of the source, as a run of another list does,
    or one that says `Unavailable`, which is given too (`--missed-receipt`);
  - both runs got the file live and from the same address;
  - the earlier file answers for a month of the year before, but has no row for the month in question;
  - the later file answers for that month.
- For a row about one quarter of the USGS report, which has a new address each time, it also takes the USGS page
  that links to every issue (`--earlier-list`) and the mirror's receipt for it (`--earlier-list-receipt`). It signs
  only if all of these hold:
  - the earlier run names this receipt, got the page live, and the receipt names this page;
  - the page names the report on the quarter before, but not the report on the quarter in question;
  - the later run got a report live whose address names that quarter. The mirror takes a new address only once a
    captured page links to it, so the report comes a few runs later;
  - that report answers for the quarter.
- The figure comes from the stored rows through `fquarry-core::data_contract::table_claim`. No flag takes a number.
- It writes the signed snapshot and, under its BLAKE3 digest, the claim that the ledger reads beside it. It replaces
  no file.
- Refusals:
  - FQUARRY-REF-222 (exit 8) if the two runs do not show the first print;
  - FQUARRY-REF-308 (exit 8) if time evidence is weak or the log does not hold it;
  - FQUARRY-REF-101 (exit 3) if the later file has no figure for the period, or is about something else;
  - FQUARRY-REF-201 (exit 3) if a figure is withheld;
  - FQUARRY-REF-267 (exit 8) if the store lacks a capture or holds a changed one.
- A missing flag is a usage error (exit 2), and so are a list of reports for a row about a month and missed runs for
  one about a quarter. An unreadable file is exit 5.

### What `xtask time-witness first-print` Does Not Claim

- It cannot see a figure that the publisher replaced between the two captures. Missed runs make that time longer. A
  fetch whose content the mirror refused counts as missed.
- It finds a report on the USGS page by the start of its file name, such as `mis-2026q4`. A report under another
  kind of name goes unnoticed there.
- It does not use the times inside the run manifests, because they come from the mirror host's own clock.
- It takes the store as `adopt` wrote it, so whoever signs must trust that account.
- It covers the four rows about the BLS index WPU1321 and the eight about the USGS tons. The rows about Vulcan's
  shipments and the MSHA hours have no first-print evidence yet, and the command refuses them.
