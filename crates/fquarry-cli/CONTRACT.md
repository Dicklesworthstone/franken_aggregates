# fquarry-cli contract

**DESIGN — candidate M0 surface:** WP-07 / BD-024 and the BD-002 registry/parser boundary;
plan §§12.4, 34.3–34.7. This contract describes the candidate source and its intended checks.
Milestone admission and independent gate receipts remain pending.

## Scope

The CLI exposes existing exact quantity, temporal, claim and journal functions through one
FMT-ENV-1 envelope. It also serves compiled command documentation, refusal documentation and
the five registered public forecast lanes.

Local unit, time and claim inputs must explicitly identify synthetic Sim data. They do not
authenticate observations, witnesses, claims or grants. Ledger queries read an existing
initialized Sim cell and check its supplied context. They never initialize, commit, recover,
repair or alter a cell.

A successful ledger check establishes integrity within the selected prefix. It does not
establish independent verification, complete opportunity coverage, real-world truth or
authority to perform an action. Reservation replay additionally checks the selected reducer's
domain laws against its explicitly supplied opening configuration.

## Cell-aware entry points (BD-024.03)

**DESIGN — plan §34.7:** `triage`, `next`, `capabilities` and `doctor` accept optional
`--cell /absolute/root`. Bare `fquarry --cell /absolute/root --json` uses the same triage path.
Without that option, they describe the build and its registry, and `triage` gives the same next action
as `next`. `capabilities` alone lists the verbs, so that the first read stays short (ADR-SURF-12);
`read_verbs` and, in `triage`, `read_due_forecasts` name the commands that show the rest. `doctor` adds
`pins` and `rider` from the compiled-in rider registry, and `parity`, `objectives`, `custody` and `witness` as
typed absences with a reason. With a cell, the routes inspect an existing owner-provisioned synthetic
Sim cell under current receipt authority; they never initialize, admit an effect or repair storage.

The reply includes the actual scoped head and cut, resource units and quanta, exact physical/free/
reserved quantities, authority ceilings and remaining exposure, modeled obligation holds/issues,
and recorded/open effect counts. Outstanding effects retain their original receipt identities.
At most 32 outstanding rows are displayed in stable order, with full and omitted counts explicit.
Aliases increase recorded-occurrence counts without creating another business effect. An empty
verified cell has zero recorded/open counts and its real opening balances, with no invented head.

`next` selects one read of an outstanding effect's original receipt, or the latest recorded receipt
when none remain. An empty cell offers the intake contract, or obligation refusal documentation when
modeled evidence blocks new admission. These are inspection directions, not authorization for a new
business effect. The same action is carried in `data.action` and checked `next_actions`.
The candidate is validated before either projection is populated. If its original opaque identity
or cell path cannot pass the action policy, both actions are withheld with `available: false` and
an explicit reason; identities and paths are never rewritten to manufacture a permitted command.

An unresolved publication returns a degraded read (`FQUARRY-REF-238`, exit 4), with head, quantities
and counts unavailable. When a bounded, valid-format recovery marker supplies an original occurrence,
the sole action is `intake --cell <same-root> --recover --occurrence=<original-id> --json`; its marker
binding is explicitly provisional and the recovery route must validate it. A missing/malformed
original identity gives `available: false`, a reason and no executable replacement action.

Current denied receipt scope returns opaque 307/7 without mandate, resource, head or recovery-identity
disclosure. A modeled obligation hold remains inspectable and produces a degraded view with a scoped
receipt read where available. `doctor` remains degraded while independent runtime/source/milestone
evidence is unavailable; local journal integrity never becomes a gate pass or external freshness claim.
Direct `cell_orientation_*` executable controls exercise discovery, original-identity recovery,
held/revoked state, missing-path non-creation and read-only control-file invariance.

## Synthetic runtime intake (BD-010)

`intake --cell /absolute/new-root --initialize scenario.json` creates an explicitly synthetic
Sim scenario in a new directory. It never replaces an existing root. Setup fixes the world,
company, physical resource definitions, exact openings, authority ceilings, scope, modeled
permit evidence and evaluation instant. Its response is `Prepared`, with the scenario digest
and an example request bound to the actual world, time, resources and usable capacity. The request
is null, with `next_request_unavailable_reason`, when no positive admission is available because
of capacity, permit coverage, enforcement or revocation. `robot-docs schemas` publishes the
complete setup and request shapes.

`intake --cell /absolute/root --input request.json` proposes a reservation, fulfilment, linked
correction or release through `fquarry-runtime` and the existing fenced authority/obligation
reducer. The strict request pins the scenario digest, full Sim world and evaluation instant;
it cannot supply grants, openings or current authority. The runtime executes the admitted work
in a native asupersync task and checks cancellation before the publication barrier. Its
candidate source does not establish independent runtime or milestone admission.

Successful effects render `CommittedSim` with the stored occurrence, receipt, exact resource
balances, head and append kind. Exact retry returns the original disposition with zero new
frames. A fresh occurrence for the same business transition creates only its alias record.
Changed semantics under an existing occurrence return FQUARRY-REF-306 (exit 6). Resource or
authority-ceiling denials are durably recorded and render FQUARRY-REF-304 (exit 6), retaining
their receipt and unchanged balances.

The same verified snapshot supplies `data.effect_state`: original reservation transition and
instant, remaining and released amounts, and fulfilment tickets keyed by their original
transition with current revision, instant and amounts. It is null when no reservation exists
for the effect. The projection is current at `data.head`, even when the requested occurrence's
stored receipt predates a later fulfilment, correction or release; it grants no new authority.

`action status --cell /absolute/root --occurrence ID` is a guarded read. It never creates,
repairs, recovers or claims a writer on the cell. It returns the recorded disposition, or
`AbsentAtHead` only after checking the complete active prefix. An unresolved publication stays
FQUARRY-REF-310 (exit 9); the executable recovery action preserves that exact cell and occurrence.
Status successfully reading an old refusal returns exit 0 and does not imply a new effect.

`intake --cell /absolute/root --recover --occurrence ID` explicitly resolves that original
publication under the exclusive recovery lock after checking current owner access and the
selected prefix's resource interpretation. It neither initializes a missing cell, claims a
writer epoch nor appends another effect. Its response is `Ok`, including for a previously
refused request, with `data.recovery.selection` (`OldHead`, `CandidateHead` or `NoPending`),
`cleanup_pending`, zero appended frames and `new_effect = false`. It returns the original
receipt or `AbsentAtHead`. A pending marker for another occurrence is refused without repair.
`--recover` requires `--occurrence` and is exclusive with `--initialize` and `--input`.
An unresolved status or intake response supplies this exact recovery argv.

Submit and recovery accept `--timeout-ms MILLISECONDS`, an integer from 0 through 30000 with
default 30000; initialization rejects that option. This is a cooperative host-time deadline
checked inside the live task before publication or recovery barriers. It neither advances the
scenario instant nor imposes an operating-system I/O watchdog. Zero permits a deterministic
expired-budget request. Only a verified absent occurrence returns FQUARRY-REF-532 (exit 5);
an exact retry returns its stored disposition and a conflicting retry stays FQUARRY-REF-306.
Expired recovery of a pending publication preserves its control files and returns
FQUARRY-REF-310 (exit 9), with an executable recovery action using the default budget.

Response serialization or a broken output pipe after a durable intake disposition or completed
recovery retains exit 9. The caller queries the original occurrence; a failed response does not authorize a
fresh effect identity. Setup and intake accept bounded local regular files or standard input.
All no-claim flags remain false. Authority and permit evidence are owner-provisioned synthetic
premises, and the immutable setup cannot serve as live tenant authorization or real-world evidence.

Direct executable regressions are in `tests/runtime_intake.rs`; runtime and storage tests
add interruption, held/revoked authority and linked resource lifecycle controls.

## Portable journal export (BD-009)

The existing `ledger replay --input query.json` route accepts an optional `export` object
with `build`, `interpretation`, `class`, `target` and `synthetic` fields. Digests use canonical
hex strings; `class` uses the admitted determinism class, and `synthetic` must stay `true`.
The response adds `data.replay_bundle`, its canonical BLAKE3 `replay_bundle_digest`, and
`CallerSuppliedMetadataRequiresIndependentExpectation` as the binding assurance. Export is
available only through `ledger replay`, uses the explicitly selected verified prefix, and
does not append, repair or debit resources. The normal query's scope and head checks apply.

When the query also supplies a reservation configuration and its replay succeeds, export adds
`data.resource_configuration` and `data.resource_configuration_digest`. The former is the exact
`fquarry.reservation-config.v1` digest preimage, including original openings rather than current
balances; the latter is the unchanged domain-separated digest bound into journal requests.
Canonicalize the exported object with RFC 8785 before saving it for `fquarry-verify journal
--resources FILE --resources-digest HEX`. The expected configuration digest must still be
provisioned independently of this export. Other ledger routes and exports without a supplied
configuration omit both fields.

The caller saves `data.replay_bundle` as canonical JSON and presents it to the separate
`fquarry-verify journal` binary with an independently supplied expectation, pinned expectation
digest, trust root and optional signed checkpoint. The producer export never creates that
external roster or witness, and supplied build metadata does not establish build admission.
Without an authenticated checkpoint the verifier can report only local historical replay.
Neither route issues a milestone gate `Pass` for this slice.

## Reading a frozen forecast (BD-020)

`forecast show` reads the committed forecast and its frozen baseline out of the verified store:
the number of distinct values, the lowest, the median, the highest and the central 50 %, 80 %
and 95 % ranges, as exact integers in the row's `publisher_unit`. The median and the ends of a
range are values of the distribution: the smallest whose cumulative probability reaches the
level, so at an exact tie the lower one. Before `forecast audit` or `forecast register` has
checked the witnesses, without a registration, or under a scoring rule without a distribution,
`forecast` is null and `forecast_absent_because` says why. The numbers are a public monitor
forecast; they claim no operating skill.

## Forecast scoring (BD-020)

**DESIGN — plan §11.4–11.5, INV-FCST-2/3:** `forecast score` reports descriptive
paired losses from persisted, checked resolutions. Its default lane is `RL-AGG-04`;
omitting `--lane` never pools other lanes under the DOT label. `--witness-config`
without `--tape-dir` refuses with FQUARRY-REF-492 (exit 2), as nothing was verified,
and so does `forecast audit` without `--tape-dir`.

`score_cohorts` separates author, publisher, series, support, publisher unit, target
vintage, resolver, scoring rule, frozen baseline, segment, lead class and model.
Every cohort retains its periods and opportunities in deterministic order. Its exact
loss totals are available for resolved scores under `mae_exact_scaled`,
`brier_exact_ratio` or `crps_discrete_exact_scaled`. An unsupported frozen rule
never receives a substitute score. No explicit
scale conversion, cross-support pooling, normalizer or inference is implied.

The top-level loss fields are populated only when exactly one cohort exists and
has scored outcomes; otherwise they are null and the cohort array supplies the
scoped results. Empty or pending outcomes are not zero-loss observations.
`net_mae_improvement_scaled` retains its existing field name: it is the baseline
**total** absolute loss minus the forecast total, not a mean. The accompanying
`scored_count` is the raw denominator. Totals use checked unsigned arithmetic,
and their signed difference is an exact decimal string, including differences
whose magnitude exceeds signed 128-bit range. Overflow of either unsigned total
refuses with FQUARRY-REF-222 (exit 8), never wraparound.

For `brier_exact_ratio`, the committed forecast and frozen baseline contain
`{"probability":{"num":"9","den":"10"}}`-shaped exact, reduced probabilities
in `[0,1]`. The registered binary resolver supplies an archived outcome of exactly
`0` or `1`; neither intake nor scoring invents a threshold over a continuous target.
The immutable receipt carries `brier_score` with both probabilities, the binary
outcome, exact squared losses, and baseline-minus-forecast improvement. Its five
legacy point-score fields are null. Existing MAE receipts omit `brier_score` and
retain their prior canonical encoding.

The report's `brier_score_totals` contains `sum_forecast_loss`, `sum_baseline_loss`,
`net_improvement`, `mean_forecast_loss`, `mean_baseline_loss`, and `mean_improvement`
as canonical exact ratios. Means divide the unweighted available-case sums by
`scored_count`. These are descriptive binary scores, without independence or
calibration claims. MAE fields are null for Brier cohorts, and Brier totals are null
for MAE cohorts. Heterogeneous or empty cohorts provide no top-level total of either
kind. Exact ratio overflow refuses with FQUARRY-REF-222 before returning a report.
Replay recomputes Brier losses from the retained commitment and outcome bytes.

For `crps_discrete_exact_scaled`, both committed streams carry a finite distribution:
`{"atoms":[{"value_scaled":"2","weight":{"num":"1","den":"1"}}]}`.
Each stream has 1–1,024 atoms with exact scaled integer locations and strictly positive,
canonical ratio weights summing to exactly one. No weights are normalized or silently
dropped. Atom order and splitting mass at an identical location do not affect the score;
the original committed bytes remain the evidence. The registered resolver supplies the
archived scaled outcome under the original publisher unit and target vintage.

The archived outcome of a row on the BLS index WPU1321 or on the USGS tons of stone or of sand and gravel is one
entry of the `claims` that `claim show --input` answers from a store, saved as a JSON file beside the snapshot. A
number typed by hand is refused for these rows with FQUARRY-REF-222 (exit 8). See `OUTCOME_CLAIMS` in
fquarry-ledger's contract.

The immutable `crps_score` receipt contains `actual_value_scaled`,
`forecast_loss_scaled`, `baseline_loss_scaled` and `improvement_scaled`.
Losses use exact finite-distribution CRPS, `E|X-y| - E|X-X'|/2`, in the target's
scaled units. Its five legacy point fields are null and `brier_score` is absent.
Existing MAE and Brier receipts omit `crps_score`, preserving their canonical bytes.
Replay recomputes the score from the retained streams and archived outcome.

`crps_score_totals` reports `sum_forecast_loss_scaled`, `sum_baseline_loss_scaled`,
`net_improvement_scaled`, `mean_forecast_loss_scaled`, `mean_baseline_loss_scaled`
and `mean_improvement_scaled` as canonical exact ratios. Means divide available-case
sums by the cohort's raw `scored_count`. MAE and Brier totals remain separate; different
rules, units or any other cohort dimensions never share a total. Invalid distribution
semantics or unrepresentable exact arithmetic refuse FQUARRY-REF-222 (exit 8); malformed
wire encodings retain FQUARRY-REF-491 (exit 8). This finite support
format does not approximate an arbitrary density or admit calibration, dependence,
promotion or operating-skill claims.

The response labels scores `AvailableCaseDescriptiveOnly`. Its `coverage` is
an audit of the **entire selected lane roster**, including unsubmitted, pending
and evidenced closed dispositions, even when `--author` narrows the score rows.
It is not a certified author-selection, horizon, regime or causal calibration.

`raw_scored_items` counts observations. `audited_effective_items` is null and
`effective_information_status` remains `PendingDependenceAudit`; the DOT
monitor receives zero admitted effective information. A raw panel of 341 or more
rows therefore cannot unlock promotion. Independent dependence, calibration and
power admission are still required. `--require-promoted` returns FQUARRY-REF-223
(exit 4) with verified witnesses while that admission is absent.

Reading an existing tape without an external witness configuration checks stored
integrity and reports `RecordedAtImportNotReverified`, with
`witness_verified = false`. Explicit `--witness-config` (or the existing
witness-config environment setting) revalidates the original tape against that
trust root before reporting `VerifiedAgainstExternalTrust`. Missing independent
witness verification withholds prospective promotion with FQUARRY-REF-308 (exit 8).
This distinction does not turn locally supplied trust roots into independent gate
receipts. All forecast results retain `PublicMonitorLaneOnly` and no operating
skill claim.

## Delimited data quarantine (BD-019.03)

`data quarantine` uses the bounded `fquarry-wire::corpus::delimited` syntax codec also
used by the isolated ingest closure. Quoted delimiters, doubled quotes and embedded
newlines belong to one logical record; CRLF/LF/CR record endings and an initial UTF-8
BOM are recognized. Blank data records are counted and processed, and malformed quote
framing, empty/duplicate header identities or no header line at all (an empty file) refuse
FQUARRY-REF-261 (exit 8) before a successful report can be emitted. Header identity follows the existing trimmed,
ASCII-case-insensitive lookup policy. Malformed-width PII checks examine the complete
logical record. Diagnostics contain source positions, never source field contents.

Source policy, column stripping, suppression, structural subtotal classification and
report construction remain in the consumer; the shared codec performs no fetching,
container extraction or normalization. The inline plain-text path retains its 512 KiB
local input limit. Accepted production totals use checked integer addition and refuse
FQUARRY-REF-261 on overflow. Synthetic parser regressions do not qualify a live source
capture or close the real-workbook ingestion gap.

### Isolated container worker (BD-019.03 / BD-011)

`data quarantine --worker-bin /absolute/path/to/fquarry-ingest` dispatches a regular
local `--file` through `fquarry-runtime::quarantine`. Build the worker from the separate
`ingest/Cargo.toml` workspace; main has no Cargo edge into ingest or its ZIP parser.
The registered `--timeout-ms` option accepts 0 through 30000 (default 30000) and requires
`--worker-bin`. Worker input is bounded to 64 MiB. Stdin remains available only on the
existing inline path. ZIP signatures on that path require the worker with REF-531/4, and so does a table with
the flag column of a `withheld_by_flag` rule, because only the worker turns its printed zeros into absences;
an unavailable optional executable also returns REF-531/4 before dispatch.

For example, a locally mirrored MSHA archive can be quarantined with:

```sh
fquarry data quarantine --file /data/Mines.zip --source msha.mines \
  --dialect msha_pipe_zip_v1 --worker-bin /opt/fquarry/fquarry-ingest \
  --timeout-ms 30000 --check-pii --emit-report --json
```

The request binds the raw input SHA-256 and exact embedded dialect-registry TOML
SHA-256. The worker verifies both before parsing; main validates a bounded strict
reply, source/dialect identity, process exit, checked row conservation, zero residual
PII, report digest, canonical exact total and ZIP provenance. Only summary counters
and digests cross the boundary; raw rows, member names and source-bearing errors do
not. Valid nonzero domain refusals retain their original code and retry argv, including
worker and timeout options. Timeouts, cancellation, output overflow and signals never
produce an accepted partial report. Both paths refuse a nonempty, nonsuppressed selected
production cell that cannot be represented as an exact integer, rather than silently
omitting its contribution to the reported total.

Successful output retains `fquarry.quarantine-result.v1` and adds `ingest_worker`
with extraction digests and the verified process witness. `CallerSuppliedLocalBytes`
and `independently_admitted = false` describe its assurance: this does not authenticate
capture provenance, rights, the caller-selected executable, or a real-source gate.
The explicit ignored cross-closure test requires `FQUARRY_INGEST_TEST_BIN` to identify
a separately built worker on the executor; invoking it without that binary fails.
`FQUARRY_TEST_BIN` names the `fquarry` that these tests start. Without it they start the one that
Cargo built beside them.

## Corpus audit (BD-019, BD-019.03)

`corpus audit --manifest FILE` decides whether a compiled FMT-CORPUS-1 manifest may enter a real-data gate. It reads no
captured file; `data verify` does that. In this order it refuses:

- a T4 source (FQUARRY-REF-251, exit 7) or an all-zero digest (FQUARRY-REF-267, exit 8);
- made-up or substituted data (FQUARRY-REF-259, exit 8) and, with `--check-absences`, a withheld cell that became 0
  (FQUARRY-REF-254, exit 3);
- a predicate set that is not the conjunction over the manifest's sources in the program's own source registry, or a
  source that this registry does not have (FQUARRY-REF-252, exit 7). A change of a source's predicates therefore asks
  for a new build of each corpus that has the source;
- grants with another digest than the manifest's, or without one for each source under its captured terms
  (FQUARRY-REF-253, exit 7). They are read from the stage that `FQUARRY_CORPUS_STAGE_DIR` names. Without that variable
  the answer has `grants_checked: false`: a folder `stage` beside the manifest may belong to another corpus;
- with `--require-noncircular`, a lineage that is circular or incomplete, or a proof that does not belong to the two
  node sets (FQUARRY-REF-270, exit 3).

An accepted manifest is internally consistent and has the rights that it names. The audit does not show that a capture
is genuine or that a grant was given; no program can issue a grant.

## Registry and argv

`registries/verbs.toml` joined to `registries/scope.toml` gives the commands (`fquarry_core::verbs`). `xtask gen-verbs`
writes that view as `src/registry/generated.rs`, and the program is built with this table: the parser, the robot
documentation, the completions and the remedies read it, and neither registry is parsed when a command starts.
`xtask gen-verbs --check` and `xtask check-allowlist` refuse a table that differs from the registries in one byte.

The registry's broad world masks describe planned route scope. Current local computation handlers require explicitly
synthetic Sim inputs; the masks do not widen that admission.

- Future milestones, unbound rows and other binaries are absent from the `fquarry` parser, and so are option values
  above the milestone. Asking for one returns FQUARRY-REF-492, exit 2, as for any unknown command or value. In
  particular, `action simulate` is unavailable at M0.
- An admitted row with an unavailable handler returns FQUARRY-REF-533, exit 4.
- Unknown, repeated or conflicting arguments return FQUARRY-REF-492, exit 2.
- `claim explain --ref ID`, `claim explain --id ID`, `claim explain ID` and `claim why ID` normalize to one
  command (§8.6). Every `claim` route takes the reference in these forms. Supplying it twice is an error.
- `claim trace` also takes `--known-at T`, as the remedies of §8.6 and §9.6 write it. It selects a stored
  reference, so it is refused like the others below until a resolver exists.
- `unit explain` accepts either `--claim ID` or `--ref ID`, never both.
- `data notice --write-notices` writes to `--out DIR`, else below `FQUARRY_STAGING_DIR`. With neither it returns
  FQUARRY-REF-492, exit 2. `robot-docs schemas` lists the files that `data export` reads below that folder.
- `--help` describes an active route without requiring its ordinary positional arguments.
- Argv is bounded to 128 arguments, 4,096 bytes per argument and 65,536 bytes in total.
  Control characters are rejected. Argument strings are never evaluated by a shell.
- The effective registry digest binds typed metadata and scope. Comments and row order are
  digest-neutral.

## Licence rider status (BD-019.01)

`fquarry policy rider-status [--show-open OPEN-LIC-1] [--workflow ID]` reports the compiled-in
`registries/rider_dispositions.toml` through `fquarry-core::data_contract::rider` (§38.7). It is
the registered remedy of FQUARRY-REF-269, so it parses and executes at M0 (INV-SURF-11).

- The owner's review identity is the compiled-in `registries/rider_trust.json`. `xtask check-rider
  sign`, which only the owner runs, writes the signatures and that identity. A workflow is reported
  as admitted only when its signature verifies under it (`fquarry_ledger::rider_review`, the check
  that `xtask` uses too). While the file holds `null`, every workflow carries its FQUARRY-REF-269
  refusal. A trust file that names a test key refuses the whole route.
- The binary loads no licensor grant: under the OPEN-LIC-1 default a workflow that needs one is
  refused even when it is signed.
- `registry_digest` is the BLAKE3 digest of the compiled-in registry bytes. A registry has no
  committed head, so `as_of` is `Unavailable` (INV-SURF-13). Validity is evaluated at the host's UTC
  clock, which is no witnessed time.
- An unknown `--show-open` item, an unknown workflow, or a registry the kernel refuses returns
  FQUARRY-REF-269, exit 7. A registry that does not decode strictly returns FQUARRY-REF-534, exit 8.
- The owner's signatures, a licensor OPEN-LIC-1 grant and independent GATE-LIC-01 verification are
  pending.

Use `fquarry capabilities --json`, `fquarry robot-docs tour` and
`fquarry robot-docs verb <command path>` to inspect the current surface. Handler availability
is separate from independent gate admission.

## Local JSON transport

`--input FILE` reads a regular local file; `--input -` reads standard input. The input limit is
512 KiB. The CLI does not fetch external URLs.

Combining a local input with a stored-reference selector (`--ref`, `--claim`, `--head`,
`--receipt` or `--known-at`) is rejected. A selector without a local input returns FQUARRY-REF-533 until
the corresponding resolver exists; a catalogue definition never substitutes for a claim.

JSON must satisfy the strict wire decoder: no duplicate keys, unknown fields, unsupported
versions, numeric negative zero or malformed exact values. Exact integers and timestamps are
canonical decimal strings. Ratios have the reduced form `{"num":"1","den":"25"}`, with a
positive denominator.

`fquarry robot-docs schemas --json` describes the input families. `data.unit_example`, `data.time_example` and
`data.claim_decision.evidence_example` are complete inputs of `unit explain`, `time cut` and `claim show`.
`data.exit_table` gives the meaning of each exit code and what the caller does then, in the words of plan §12.4.

### Unit input: fquarry.unit-query.v1

Top-level fields:

| Field | Meaning |
|---|---|
| `schema` | `"fquarry.unit-query.v1"` |
| `world` | Core Sim world, for example `{"Sim":["example-run","example-world"]}` |
| `synthetic` | Must be `true` |
| `source` | `QuantityRecord`: `quantity`, `support`, `cut`, `counted_flow` |
| `at` | Exact POSIX-nanosecond timestamp string |
| `target_unit` | Optional `"Short"` or `"Metric"` |
| `moisture` | Optional object containing `bridge` and `method` |

A quantity contains an exact `amount` and a basis naming `unit`, `state` and `denominator`.
A moisture bridge names `from`, `to` and its conversion card. The card binds its method,
half-open validity interval, support, evidence cut, counted flow and wet- or dry-basis moisture
fraction. The core checks those bindings; the CLI does not infer moisture or an SSD conversion.

`unit explain` without input returns the basis catalogue. With input it reports exact
conversion, any wet/dry mass pair and the supplied card. Catalogue-only output explicitly has
no observation card.

The published synthetic example starts with 25 short tons as weighed and water equal to
1/25 of wet mass. Its independently derivable result is 24 dry short tons plus 1 short ton of
water. At the exact definition 1 short ton = 0.90718474 metric tonnes, the dry component is
21.77243376 metric tonnes. No stock or cash effect is created.

### Time input: fquarry.time-query.v1

Top-level fields are `schema`, `synthetic`, `cut`, optional `stamp` and optional `membership`.

`cut` is `EvidenceCutFields`: `world`, `valid_at`, `known_at`, `recorded_head`, `calendar`,
`source_cut` and `completeness`. Its world must be Sim and `synthetic` must be true.
`known_at` and observation availability use the core's typed availability bounds.

`stamp`, when supplied, is a `TemporalStamp` with its valid interval, observation time,
first availability and recorded position. `membership` supplies journal positions
(`sequence` and frame digest) for the declared head. Membership without a stamp is rejected.

The result reports the constructed cut and, when requested, temporal eligibility.
Unknown or partial source completeness preserves the useful result with
FQUARRY-REF-309 degradation and exit 4. Supplied witness names and membership are synthetic
assertions, not independent chronology proof.

### Claim input: fquarry.claim-query.v1

Top-level fields are:

| Field | Meaning |
|---|---|
| `schema` | `"fquarry.claim-query.v1"` |
| `synthetic` | Must be `true` |
| `cut` | Validated core `EvidenceCut`, serialized as `id` and `fields` |
| `claims` | Between 1 and 128 `ClaimInput` objects |
| `recipe` | Optional core `SumRecipe`; required for more than one claim |
| `decision` | Optional finite threshold model; absent or null preserves the ordinary claim read |

Each `ClaimInput` has `scope`, `evidence` and `value`. `scope` is a core `ClaimScope`;
the cut and every claim scope must identify Sim. `evidence` is `SourceEvidence`
(`record`, evidence `class`, `restrictions`, and an optional `calibration` status). No
caller-supplied grant is accepted.

A `decision` contains `root` (`fquarry.finite-uncertainty.v1`), `expected_root`,
`requirements`, `sources` (additional `ClaimInput` objects), and an exact `threshold`
`Qty`. Target claims and decision sources together are limited to 128. The target is
the existing single claim or explicit sum recipe. Requirements independently declare
`scope`, `material_bindings`, `variants`, `probability_law`, `evidence` and
`zero_sensitivity_proofs`; the handler never derives them from the candidate root.
Cut, target, model, requirement and source scopes must all be Sim. Core resolution
validates the expected root, complete material/latent/variant roster, source identities
and target anchor before projection at the supplied evidence cut. Supplied requirements
and proof references remain caller declarations, not authenticated evidence.

`value` is tagged by `kind`:

- `Numeric`: `quantity`, `population`, `expected_population` digest and value `state`.
- `Missing`: a typed state such as `Unknown`, `NotObservable`, `Conflicted`, `Stale`,
  `Suppressed`, `NotApplicable` or `Indeterminate`.
- `Absent`: a typed `absence`, itself tagged as `Uninformative`, `SensitiveSearch` or
  `BelowThreshold`, with that variant's required evidence.

The core recomputes cut identity and validates population/search digests, counting scope,
quantity bases, restrictions and absence semantics. Do not substitute invented digest
placeholders. `tests/domain_queries.rs::sum_query` demonstrates constructing a complete
synthetic input with the core constructors.

Restricted or suppressed output is only `{"state":"Redacted"}` and carries no disclosed cut.
Other output remains labeled `CallerSuppliedSyntheticInput` with
`independent_verification = false`. Restricted model or requirement evidence and
restricted or suppressed components, including cancelled inputs, also produce only
Redacted before witness or numerical diagnostics can disclose details.

A supplied model changes the ordinary projection to Estimated or Indeterminate.
`claim explain --show-flip` and `claim why --show-flip` return exact finite
threshold-difference bounds, extremizing world witnesses, direction and permitted
probabilities in `flip_analysis.visible_decision_boundary`. Held assumptions include
the explicit affine graph, joint worlds, component projections and consumer declarations.
Coverage stays `ConditionalOnDeclaredWorlds`; no independence, continuous coverage or
operational feasibility is inferred. `derived_flip_margin` is null because no named
scalar slice is admitted. Unquantified residuals withhold probabilities. Without
`--show-flip`, an admitted model reports NotRequested; absent models retain Unavailable.

### Computing finite evidence value (BD-040)

**DESIGN — plan §27.4 / KA-AGG-26:** the optional `decision.evidence_study` contains
`expected_root`, `evidence` (`SourceEvidence`) and a `study` with schema
`fquarry.finite-evidence-study.v1`. It binds the same resolved uncertainty digest,
the exact complete joint-world roster, and the cut's `valid_at` decision instant.
Restricted study evidence returns the same opaque Redacted result before semantic
study errors can disclose its values. A source reference does not authenticate a
diagnostic, payoff, legal permission or sampling support.

The study declares actions, a safe fallback, no-study availability, each world's
complete common-basis `ExactMoney` payoff table and lawful actions, and each observable
outcome's arrival instant, available actions and complete `P(outcome | world)` row.
`no_study_actions` fixes the common offered opportunity set. Outcomes may narrow that
set; this slice does not add new opportunities after a study. Statewise benchmarks
exclude actions outside it, even if such actions have supplied payoff rows.
Each world's outcome probabilities must sum exactly to one. The core enumerates the
bounded `DeterministicObservable` policy class: one action per result, shared across
every world that can produce that result. `MinimaxExpectedRegret` takes expectation
over test noise before the worst state; `WorstRealization` also maximizes over the
possible result. Neither criterion supplies a prior or EVSI. Diagnostic noise may
randomize the resulting action despite the deterministic observation map; this is
conditional policy regret reduction, not an information-only value or a randomized
minimax optimum.

Lawfulness must hold in every compatible state. Results after the explicitly
inclusive `exercise_deadline` permit only the fallback, retaining the same original
opportunity benchmark. The unconditional nonnegative study/holding cost is added
once, and all expected regrets remain exact major-currency ratios with the complete
money basis. The supplied payoff table already expresses the common cash dates and
horizon; the evaluator does not invent discounting or branch-dependent delay losses.
An expensive or late test can have negative net reduction. A tie retains NoStudy.

Claim reads return `data.evidence_value` with the no-study action, observable policy,
state regrets, binding worlds, compatible states after each outcome, cost, net regret
reduction and the preferred alternative **within the declared model**. `--show-flip`
also exposes the supplied study for inspection. The projection always withholds
operational recommendation and action authority. An Indeterminate uncertainty root
keeps the evidence result Indeterminate even when its finite conditional arithmetic
is available. No evidence purchase, plan mutation or external action occurs.

`robot-docs schemas` supplies a complete executable synthetic input, with computed
population and uncertainty digests, at `data.claim_decision.evidence_example`:

~~~sh
fquarry robot-docs schemas --json | jq '.data.claim_decision.evidence_example' > evidence.json
fquarry claim explain --input evidence.json --show-flip --json
~~~

Its KA-AGG-26 premises are +$200/−$1,200 versus a $0 fallback, a symmetric 95% test and
$50 cost. The exact deterministic answer is $200 no-study regret, $10/$60 conditional
state regrets, $110 worst regret after cost and $90 net reduction. Both worlds remain
possible after either outcome. These are synthetic producer controls, not the held
ten-card BD-040 pilot, independent gate admission or proof of real-world usefulness.

### Claims on stored tables: fquarry.table-claim-query.v1

`claim show --input` also answers from the tables that `fquarry-ingest adopt` stored (BD-019.07). No other claim
route takes this schema (FQUARRY-REF-492, exit 2).

| Field | Meaning |
|---|---|
| `schema` | `"fquarry.table-claim-query.v1"` |
| `store` | The folder that `adopt` wrote |
| `claims` | Between 1 and 128 of `{claim, receipt_sha256, support, period}` |
| `operation` | Optional: `sum`, or `ratio` or `compare` of exactly two claims |

`claim` is an id from core's `MEASURES`; an unknown one refuses with the list. `receipt_sha256` is the mirror
receipt of the file. `support` is a postal code, or `US` for every row of a file that names states. `period` is a
year and is left out for a list as it stood at the capture. A claim on BLS quarry counts takes a quarter such as
`2026-Q1`, and also a county's five digits as `support`. A claim on the crushed stone or the sand and gravel that
USGS reports takes a state or `US` and a year or quarter, and answers in metric tons. A claim on the BLS price index
takes `US` and a month such as `2026-11`, or a year for its average, and answers in thousandths of an index point. A
figure that BLS or USGS withholds or does not survey refuses with FQUARRY-REF-201 (exit 3).

Each answer gives value, unit, support, period, capture time, first availability (`Unknown` as long as no outside
witness proves it), evidence class, publisher, licence tier, the digests of receipt,
content, terms and rows, the rows used and excluded, and findings such as a printed total that differs. A
combination comes in `result`, only for claims of one measure (FQUARRY-REF-101, exit 3). The rows' digest is
checked before the first row is read. A missing or changed file, or a record of another receipt, refuses with
FQUARRY-REF-267 (exit 8). World is Reality for a public capture. If any file is a fixture, it is Sim and
`synthetic` is true. The route writes nothing and fetches nothing.

No claim: the store's digests show that the bytes are those that `adopt` wrote, not that the publisher is right.

### Ledger input: fquarry.ledger-query.v1

A minimal genesis request, usable only for an already initialized matching cell, is:

~~~json
{
  "schema": "fquarry.ledger-query.v1",
  "synthetic": true,
  "store": "/absolute/path/to/existing-store",
  "cell": "synthetic-company",
  "run": "synthetic-run",
  "world": "synthetic-world",
  "cut": "synthetic-cut",
  "expected_tip": null,
  "reservation": null
}
~~~

`expected_tip` is required. Explicit `null` selects genesis; omitting the field is a wire
error. A nonempty tip is `{"digest":"<64 lowercase hex characters>","sequence":"<integer>"}`.
The selected cell's run, world and cut must match the request.

Default reads check the explicitly expected active tip. `--historical` selects the declared
committed prefix. `--require-current` retains available data and the served head but withholds
current-decision admission with FQUARRY-REF-238 and exit 4. It cannot be combined with
`--historical`.

Optional `reservation` contains `scope`, `resources`, `expected_configuration` and
`authorized`. Its scope names asset, support and interval. Each resource names `id`, `unit`,
`quantum` and exact `opening`. The configuration digest is checked before replay. The flag
selects plain or authorized historical reservation replay; it grants no new authority.

Optional `imports` asks whether the imported evidence of the cell carries a current decision (BD-059.01). It contains

- `sources`: for each source its `source`, `support`, `first` number, `key_id` and Ed25519 `public_key` in hex;
- `evaluated_at`: `{"Witnessed":{"at":"<ns>","witness":"<id>"}}` or `"Unknown"`;
- `required`: for each support that the decision needs, `max_age_ns` and `max_processing_lag_ns`, or `null` if its
  limits are unknown.

The answer then reports age, lag, limits, coverage and the reason of a refusal per support in
`read_evidence.supports`, and per source in `imports` the distinct events, gaps, missing numbers, open conflicts and the
number to go on with. At most 32 gaps and 32 conflicts of a source are listed; the counts are exact. With
`--require-current` the admission is `Eligible` when every required support is whole and within its limits. The
roster, the time and the limits are the caller's. Without `imports` no support is required and `--require-current`
always withholds.

Without a reservation configuration, replay checks effect identities. With one, it also runs
the existing reducer and reports physical, reserved and free amounts. Raw request bodies are
not exported. Results identify `VerifiedWithinSelectedPrefix`, retain unknown coverage and
independent-verification status, and report zero appended frames.

## Envelopes, refusals and limits

Each response is one canonical FMT-ENV-1 JSON object. Its process exit matches its typed
status, and the permanent/provisional no-claim flags remain false. Unavailable cut fields are
explicitly null rather than fabricated. Metadata views use Replay; public forecast-lane
documentation uses Reality; synthetic computations retain their Sim label.

| Code / exit | Meaning on this surface |
|---|---|
| 492 / 2 | Invalid argv, conflicting selectors or incompatible query form |
| 533 / 4 | Registered route or stored-reference integration unavailable |
| 309 / 4 | Incomplete source cut |
| 238 / 4 | Current-read evidence unavailable or unresolved read recovery |
| 235 / 5 | Local input or store I/O failure |
| 231 / 6 | Ledger context or expected-head conflict |
| 307 / 7 | Local input lacks the required synthetic Sim scope |
| 491 / 8 | Strict JSON, schema or exact-value failure |
| 236 / 8 | Input or archival budget exceeded |
| 232 / 8 | Invalid ledger object or reservation configuration |

Core domain errors retain their registered code and exit. Ledger query routes create no new
uncertain transaction; an existing unresolved cell is a degraded read. Runtime intake and
original-occurrence status/recovery retain exit 9 as specified above.

`registries/refusal_docs.toml` supplies documentation, not the complete BD-007 refusal API or
a grant. Executable recovery remains a parser-checked documentation action. Forecast lanes
remain public-release monitors with pending qualification and no operating-skill claim.

Tests under `tests/` and the repository's RCH checks provide the validation seams. Their
presence alone is not a passing run or an independent gate receipt.

## Stored cell ledger reads

DESIGN (BD-024.02 / BD-009): `ledger show|trace|verify|replay --cell DIR` resolves
the installed owner-provisioned synthetic scenario and its exact resource configuration.
The default selects the active committed head; `--head active`, `--head genesis`,
`--head DIGEST` and `--receipt OCCURRENCE` are explicit alternatives. A receipt alias
resolves to the original durable disposition and its original prefix. Unknown heads
and absent receipts refuse instead of falling back to the active head. `--cell` and
`--input` are exclusive, as are `--head` and `--receipt`.

Named cuts and replay default to a historical read. `--require-current` evaluates
the selected cut as a current-purpose read; missing source watermarks and freshness
limits yield REF-238/4 with the usable scoped projection retained. `--historical`
is exclusive with `--require-current`. Local integrity, recorded admission arithmetic
and current receipt access never certify external observations or independent coverage.

The runtime checks current receipt authority before storage access, during selection
under the shared cell lock, and before returning. A historical receipt does not revive
a revoked read scope. Replay folds the selected prefix against the installed opening
and exposes exact physical, reserved and free balances, without reauthorizing old
business effects. These routes never initialize, recover, claim a writer or append.
Pending storage recovery returns REF-238/4 with no invented cut or transaction.

`ledger replay --cell DIR --export-binding FILE` also emits the portable replay bundle
and exact original resource configuration for that selected cut. The binding file uses
the existing `build`, `interpretation`, `class`, `target` and `synthetic` fields and strict
bounded JSON decoding. It requires `--cell`, excludes `--input`, and retains the isolated
owner-provisioned synthetic Sim scope; `synthetic` must remain true. Current receipt
authority and installed-configuration replay run before disclosure. Active, named-head,
genesis and original-receipt exports all preserve their selected terminal; an alias exports
the original receipt prefix. Current balances never replace original resource openings.

The output carries `replay_bundle`, its canonical digest, `resource_configuration` and
its domain-separated digest for the separate verifier. The supplied binding remains caller
metadata requiring independently provisioned verifier expectations, trust and any witness;
it grants no build or gate admission. Export appends no frames and claims no writer.
As with other stored reads, a current-freshness refusal can retain the scoped historical
export. The separate-verifier integration seam is `tests/e2e/bd-009.sh`.

### Continuing witnessed registrations

DESIGN (BD-020, ADR-FCST-01/02): `forecast register --opportunity ID --tape-dir DIR
--entry-dir DIR --witness-config FILE` admits a complete independently witnessed bundle
for an unfilled opportunity in the original frozen roster. The entry directory supplies
`commitment.json`, `distribution.bin`, `baseline.bin`, `as_of_inputs.bin`, `witness.json` and its
time proof `witness.time.json`, each bounded to 2 MiB. Trust remains separately supplied; the CLI never mints a witness or
edits the Day-1 source tape. Optional `--baseline` and `--dist` assertions are checked before
append. The response identifies `Appended`, `ExactRetry` or the existing
`ImportedRegistration` path in `registration_action`. Exact retry preserves the existing
registration and creates no new frame, including after resolution. Existing forecasts and
dispositions cannot be replaced and new opportunities cannot be invented. The new registration
is reachable through ordinary show, resolve, score and audit routes; all existing
`PublicMonitorLaneOnly` limits remain.

`forecast due --tape-dir DIR` lists each due roster row's own fields plus `disposition`. The shape is
the same with and without a journal; `disposition` is null while no journal records one.

### Exact interval calibration

`forecast score` exposes `interval_calibration` within each finite-discrete CRPS cohort.
It reports matched candidate/baseline coverage fractions, covered counts, exact width and
interval-score totals, baseline-minus-candidate interval-score improvement, and each
observation's endpoints and discrete PIT bounds. Every level carries its scored denominator;
`unscored_registered_count` retains missing outcomes within that cohort, and the existing
complete lane coverage audit remains visible. Mean width or interval score is the exact
total divided by that denominator. Top-level calibration appears only for one compatible
cohort; incompatible scopes are never pooled.

Schema `fquarry.discrete_calibration.v1` fixes 50%, 80% and 95% equal-tailed inverse-CDF
intervals, inclusive coverage and PIT bounds `[F(y-), F(y)]`. The response states these
conventions. Repeated reads preserve the journal head and existing witness assurance.
Diagnostics remain available-case descriptive; observed counts do not become effective
information, calibration qualification or operating-skill claims.

## Explicit XLSX and BIFF8 table selection

DESIGN (BD-019.03 / ADR-DATA-05): `data quarantine --file FILE --worker-bin ABSOLUTE
--workbook-table TABLE.json --dialect ID --source ID` sends actual XLSX or binary BIFF8 bytes to the
isolated ingest worker. `TABLE.json` is a strict JSON object of at most 8 KiB:

~~~json
{
  "sheet": "2025",
  "header_row": 4,
  "first_data_row": 5,
  "last_data_row": 6,
  "columns": [
    {"column": "A", "expected_header": "Permit", "output_header": "PERMIT_ID"},
    {"column": "B", "expected_header": "Total Tons Production", "output_header": "PRODUCTION_TONS"}
  ]
}
~~~

These coordinates are illustrative, not a declaration of any publisher's layout. The
caller declares the exact sheet, header, data interval and ordered column mapping; the
decoder verifies them against the workbook. It never chooses a year, sheet or header by
guessing. Hidden and sparse rows within the selected interval participate in row accounting.
The returned row count and total cover that declared interval only. The envelope retains
`workbook_selection` and workbook/worksheet digests beside the verified process witness.

The selection participates in request/reply identity and is preserved in refusal remedies.
Supplying it without a worker is a usage error; input must match the declared workbook dialect.
Main reads the selection as bounded data and sends canonical JSON as one scalar worker
argument; the worker receives filesystem permission only for the selected input workbook.
Selected formulas are refused even when a cached value exists; no formula engine runs.
Headers cannot rename registered PII out of its drop policy, and original numeric spellings
remain covered by residual checks before exact number conversion can hide copied values.

For `va_dmm_xls_biff8_v1`, the native path reads CFB v3 containers with 512-byte sectors,
including ordinary FAT and mini-stream Workbook storage. It verifies the named BIFF8 sheet
and native headers, supports shared/continued Unicode strings and exact integral NUMBER,
RK and MULRK values, and preserves empty, hidden, suppressed and subtotal rows. Binary
floating-point cells must represent exact `i128` integers; fractional, nonfinite and
out-of-range numeric values refuse. Selected formulas, date/custom numeric styles, error
cells, intersecting merges and populated unmapped columns also refuse. This finite contract
does not evaluate formulas or infer displayed formatting. Selection is limited to 65,536
rows and 256 columns, with the shared selection budgets still enforced.

The BIFF8 response includes `biff8_workbook` container, Workbook-stream and selected-worksheet
hashes, stream bytes, physical sector count and scanned-record count. Only this native path
sets `parsed_ole2_biff8 = true`; the old BIFF8TBL synthetic fixture framing remains a fixture
and carries no native evidence. Main never parses binary workbook records. Real OLE2 input
without an explicit worker returns REF-531/4; the worker requires an explicit table selection.

These routes supply scoped local-file parses. They grant no source authenticity, complete
workbook coverage, unit conversion, corpus admission or independent gate receipt.

## Explicit native JSON table selection

DESIGN (BD-019.03 / ADR-DATA-05): `data quarantine --file FILE --worker-bin ABSOLUTE
--json-table TABLE.json --dialect ID --source ID` sends native JSON bytes to the isolated
ingest worker. `--json-table` requires `--worker-bin` and is mutually exclusive with
`--workbook-table`. The input must be a regular local file; stdin is not supported on this
worker route. Main reads the selection as bounded data, binds it to the request and verifies
the reply. It does not decode the source document.

`TABLE.json` is a strict JSON object of at most 8 KiB, with an RFC 6901 `pointer`, a `shape`
and an ordered `columns` mapping. For the synthetic document
`{"records":[{"record_id":"synthetic-1","quantity":25}]}`, an illustrative selection is:

~~~json
{
  "pointer": "/records",
  "shape": "record_array",
  "columns": [
    {"field": "record_id", "output_header": "ID"},
    {"field": "quantity", "output_header": "SOURCE_TONS"}
  ]
}
~~~

With `--source sec.edgar --dialect sec_edgar_json_v1`, this fixture has one selected row
and `accepted_tons_sum = "25"`; the registered native unit is `st`. This caller-supplied
mapping does not establish a publisher schema or validate the fixture's units, and no unit
conversion occurs.

`record_array` selects an array of record objects. `arcgis_feature_set` selects an object
containing `features`, then reads each feature's `attributes` object. An empty pointer selects
the document root; pointer escapes are limited to RFC 6901 `~0` and `~1`. Native field names
are exact and unique, and output headers must be unique without regard to ASCII case. Every
selected record must have exactly the mapped fields: missing fields, additional fields,
nonobject rows and nested cell arrays or objects refuse. All selected rows participate in
row conservation. Native JSON is accepted only under the registered `json`, `json_or_html`,
`csv_or_json` and `arcgis_json_or_csv` containers; the last requires `arcgis_feature_set`.
JSON-looking input without a selection refuses, and a JSON-only dialect cannot fall back to
delimited text.

`bls_series` reads a whole answer of the BLS public data API. Its pointer is empty, and its columns must take all
eight fields: `seriesID`, `year`, `period`, `periodName`, `latest`, `value`, `footnotes/code` and
`footnotes/text`. The rules are in the `fquarry-ingest` contract.

The decoder preserves number lexemes without binary floating-point conversion. Mathematically
integral decimal and exponent values become exact checked `i128` integers; out-of-range
integers refuse. Nonintegral numbers remain lexical text. The worker's accepted-tons total
uses the first available `PRODUCTION_TONS`, `SOURCE_TONS` or `TONS` column and refuses a
noninteger value in that column. Native JSON `null` produces `NotObservable` with raw token
`null`; it differs from empty strings, text `"null"`, numeric zero and agency suppressions,
and does not increase the suppression count. Surrounding whitespace in text is preserved;
suppression and zero-coercion policy checks still recognize padded tokens.

Duplicate decoded object keys refuse throughout the document, including unselected metadata
and equivalent escaped keys. Registered native PII columns cannot be aliased into retained
columns; residual checks cover original numeric spellings as well as normalized values.
Selected ArcGIS errors, enclosing error objects, `exceededTransferLimit: true` and malformed
transfer-limit flags refuse. An absent or false transfer-limit flag permits inspection of
the selected response; it does not prove service-wide completeness. No pagination or geometry
interpretation occurs.

The worker enforces a 64 MiB input budget, depth and decoded-data limits, and selection limits
of 250,000 rows, 256 columns and 2,000,000 cells. Selection bytes and source bytes participate
in request/reply identity. `data.ingest_worker.json_table_selection` preserves the selection;
`data.ingest_worker.json_table` reports the document SHA-256 and selected row, column and null
counts beside the verified process witness. Refusal remedies preserve the selected route.
Raw rows do not cross the worker's summary boundary.

These results describe caller-supplied local bytes and the selected response only. They grant
no source authenticity, whole-document or whole-service coverage, publisher schema admission,
licence admission, unit conversion, corpus admission or independent gate receipt.

## Explicit PDF table selection

DESIGN (BD-019.06): `data quarantine --file FILE --worker-bin ABSOLUTE --pdf-table TABLE.json --dialect ID
--source ID` reads one described table on the pages of a PDF. `TABLE.json` is a strict JSON object of at most 8 KiB;
its fields are the `PdfTableSelection` of `fquarry-wire`. The option needs `--worker-bin` and excludes
`--workbook-table` and `--json-table` (FQUARRY-REF-492, exit 2). A PDF without a worker refuses with
FQUARRY-REF-531 (exit 4).

`data.ingest_worker.pdf_table_selection` repeats the request. `data.ingest_worker.pdf_table` gives the digests of
the document and of the extractor's output, the extractor's version, the rows per page, the counts per column
and the margin report. If the printed totals contradict the figures, the command refuses with FQUARRY-REF-261
(exit 8, `pdf_totals_mismatch`), and `data.pdf_table_margins` gives the same report with the lines that do not
add up. The ingest contract says what each kind of margin evidence proves.

## Classified economics through existing synthetic routes

**DESIGN — BD-049.01 / BD-042.01, plan §§25.4 and 33.5:** `intake --initialize`
accepts an explicit scenario `economic_scope`; subsequent fulfilment and correction inputs
carry `economics` drafts. No additional verb or external-accounting permission is introduced.
The runtime contract defines the exact scope, bounds, correction lineage and atomic refusal.

`robot-docs schemas` includes `synthetic_intake.economic_scenario_example` and
`synthetic_intake.economic_fulfilment_example` with complete serialized money and draft types.
Initialize the scenario, submit its returned `next_request` reservation, then replace the
fulfilment template's placeholder digest with `data.scenario.scenario_digest` from setup.
The example stipulates a balanced $25 recognition for a 20-unit physical fulfilment; the amount
is an explicit synthetic premise, not a calculated sales price.

The command responses expose `data.economic_projection`: a bounded exact-cent projection
with full money basis, scope, event counts, leg-family totals, source/fold digests and
`NotBookedInFA` close status. `action status`, `intake --recover`, the cell-aware entry
points and `ledger --cell` reads use their own selected verified head. A historical
`--receipt` read preserves the original economic cut, including when the selector is an alias.
A resource-only scenario returns null rather than an invented monetary zero. Configured
fulfilments without drafts and requests with foreign policy or money basis refuse before
publication. Existing opaque receipt authorization and unknown-outcome rules still apply.
