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

## Registry and argv

`registries/verbs.toml` supplies typed command metadata. `Registry::embedded()` validates it
and joins it to `registries/scope.toml`. The parser and robot documentation consume that same
effective view.

The current implementation compiles the view from embedded TOML when invoked. It does not yet
provide `xtask gen-verbs`, a generated source artifact or its drift check; BD-002 remains open.
The registry's broad world masks describe planned route scope. Current local computation
handlers require explicitly synthetic Sim inputs; the masks do not widen that admission.

- Future milestones, unbound rows and other binaries are absent from the `fquarry` parser.
  In particular, `action simulate` is unavailable at M0.
- An admitted row with an unavailable handler returns FQUARRY-REF-533, exit 4.
- Unknown, repeated or conflicting arguments return FQUARRY-REF-492, exit 2.
- `claim explain --ref ID`, `claim explain ID` and `claim why ID` normalize to one command.
  Supplying the reference twice is an error.
- `unit explain` accepts either `--claim ID` or `--ref ID`, never both.
- `--help` describes an active route without requiring its ordinary positional arguments.
- Argv is bounded to 128 arguments, 4,096 bytes per argument and 65,536 bytes in total.
  Control characters are rejected. Argument strings are never evaluated by a shell.
- The effective registry digest binds typed metadata and scope. Comments and row order are
  digest-neutral.

## Licence rider status (BD-019.01)

`fquarry policy rider-status [--show-open OPEN-LIC-1] [--workflow ID]` reports the compiled-in
`registries/rider_dispositions.toml` through `fquarry-core::data_contract::rider` (§38.7). It is
the registered remedy of FQUARRY-REF-269, so it parses and executes at M0 (INV-SURF-11).

- The binary loads no owner review trust root and no licensor grant: every disposition is
  reported `UnsignedOrPending` under the OPEN-LIC-1 fail-closed default, and every workflow
  carries its FQUARRY-REF-269 refusal. The route never reports a workflow as admitted.
- The served cut is that registry: `cut_id` names the evaluation second and `committed_head` is
  the BLAKE3 digest of the compiled-in registry bytes. Evaluation uses the host UTC clock.
- An unknown `--show-open` item, an unknown workflow, or a registry the kernel refuses returns
  FQUARRY-REF-269, exit 7. A registry that does not decode strictly returns FQUARRY-REF-534, exit 8.
- Owner-signed dispositions, a licensor OPEN-LIC-1 grant and independent GATE-LIC-01
  verification remain owner-gated and pending.

Use `fquarry capabilities --json`, `fquarry robot-docs tour` and
`fquarry robot-docs verb <command path>` to inspect the current surface. Handler availability
is separate from independent gate admission.

## Local JSON transport

`--input FILE` reads a regular local file; `--input -` reads standard input. The input limit is
512 KiB. The CLI does not fetch external URLs.

Combining a local input with a stored-reference selector (`--ref`, `--claim`, `--head` or
`--receipt`) is rejected. A selector without a local input returns FQUARRY-REF-533 until
the corresponding resolver exists; a catalogue definition never substitutes for a claim.

JSON must satisfy the strict wire decoder: no duplicate keys, unknown fields, unsupported
versions, numeric negative zero or malformed exact values. Exact integers and timestamps are
canonical decimal strings. Ratios have the reduced form `{"num":"1","den":"25"}`, with a
positive denominator.

`fquarry robot-docs schemas --json` describes the input families and includes a complete
`data.unit_example` payload.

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

Each `ClaimInput` has `scope`, `evidence` and `value`. `scope` is a core `ClaimScope`;
the cut and every claim scope must identify Sim. `evidence` is `SourceEvidence`
(`record`, evidence `class`, and `restrictions`). No caller-supplied grant is accepted.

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
`independent_verification = false`. Flip analysis remains explicitly unavailable.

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

Core domain errors retain their registered code and exit. This read surface creates no new
uncertain transaction and emits no exit 9; an existing unresolved cell is a degraded read.

`registries/refusal_docs.toml` supplies documentation, not the complete BD-007 refusal API or
a grant. Executable recovery remains a parser-checked documentation action. Forecast lanes
remain public-release monitors with pending qualification and no operating-skill claim.

Tests under `tests/` and the repository's RCH checks provide the validation seams. Their
presence alone is not a passing run or an independent gate receipt.
