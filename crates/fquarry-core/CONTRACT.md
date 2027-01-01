# fquarry-core — pure domain foundations

DESIGN: WP-02 / BD-004–006, ADR-CORE-01–03 and ADR-CLAIM-01–03, plan §§8–9 and 25.4. This M0 package is admitted by
`registries/scope.toml`. It owns domain values and pure checked operations; it performs no I/O or business
effects and has no runtime dependency.

## Exact arithmetic and prepared money

Inputs carry an exact ratio or checked integer, a versioned FA unit reference, currency, minor-unit scale,
price date, period, every price comparison axis, quantity-basis reference and rounding policy. No float
constructor exists. Structural validity does not establish registry admission or the FA unit crosswalk.

`ExactRatio` reduces with unsigned magnitudes, including `i128::MIN`; zero is `0/1`. Arithmetic cross-cancels
before multiplication and refuses unrepresentable intermediate results. Ordering uses Euclidean quotients
without overflowing cross-products. The existing wire codec preserves canonical decimal-string components
and rejects noncanonical spellings. Domain arithmetic failures use FQUARRY-REF-104 (exit 3); malformed wire
values retain the wire failure classification, FQUARRY-REF-491 (exit 8).

`Money` carries checked `i128` minor units and its complete basis. `UnitRate::charge` accepts only the matching
quantity-basis reference and returns `ExactMoney` in major currency units. Same-basis sums stay unrounded until
`ExactMoney::post`: half-even by default, with the explicit plan-named Texas half-up alternative. Every posting
returns a signed exact residual, satisfying input = prepared minor units / scale + residual.

`allocate_posting` rounds the combined exact amount once, then allocates minor units by largest remainder,
with a stable business-key tie break. Output is sorted by key. Negative and mixed-sign lines preserve the
combined total. Empty or duplicate keys, invalid bases, incompatible axes, unknown rounding and arithmetic
overflow refuse with 104. `FreightSettlement` retains product revenue, freight billing and carrier cost as
three separate gross legs.

## Known answers and executable use

The independent KAT-AGG-04 arithmetic is `(-940) × (22000/1653) = -20680000/1653 USD`. Rounding once gives
`-1251059` cents and residual `527/165300 USD`; prematurely using `13.309 USD/st` gives `-1251046` cents.
The 13-cent gap is a negative control. Tests also cover both signs of half-even/half-up ties, ratio boundaries,
every money-basis axis, gross freight, signed allocation and input-order invariance.

The `exact_settlement` example accepts exact rate and quantity components and prints the resulting prepared
amount and residual. Every output is explicitly synthetic and `NotBookedInFA`. It is a developer example,
not the registered `unit explain` route; that route requires claim storage and read-cut evidence in BD-024.

No-claims: no booked FA money, FX conversion, price-level adjustment, tax applicability, accounting-policy
qualification, quantity-registry admission, or independent gate receipt. This is bounded checked arithmetic,
not arbitrary-precision arithmetic. BD-005 remains open until its specified completion evidence exists.

## Quantity bases and moisture conversion

`Qty` binds an exact amount to its ton unit, mass state and counted ton denominator. Signed reporting deltas
are supported; physical moisture conversions require nonnegative mass. `QuantityRecord` adds support,
immutable evidence-cut and counted-flow identities. Same-basis arithmetic checks every physical axis.
Short-ton/metric-tonne conversion uses exactly `45359237/50000000` tonnes per short ton. `Pounds` uses exactly
2,000 pounds per short ton. Conversions never round or mutate stock.

`MoistureBasisBridge` requires a conversion card with the same support, cut and flow, an exactly matching
method and edition, a moisture-claim reference and a half-open validity interval covering its use. Wet-basis
moisture means water/wet; dry-basis moisture means water/dry. `MassBasisPair` verifies wet = dry + water exactly
and rejects negative components. Deserialization repeats the moisture, direction and conservation checks.
Missing or incompatible bases and context refuse with 102 (exit 3); expired cards, method mismatches and SSD
conversion through a wet/dry card refuse with 103 (exit 3). Ratio arithmetic retains 104 (exit 3).

Canonical quantity-basis identifiers include all three axes, with distinct identities for all 36 combinations.
`Qty::charge` derives the rate's required basis from the actual typed quantity. Explicit rate-unit conversion
uses the reciprocal physical factor and retains every money axis. `sum_priced_quantities` returns exact
same-basis quantity and money sums; it refuses empty cohorts or incompatible quantity/price axes with 102,
and currency, money unit, date, period, scale or rounding mismatches with 104. It does not infer cohort
membership, certify matched coverage or deduplicate tickets.

The independent mass known answer is 25 st wet at 4% water/wet = 24 st dry + 1 st water, with 24 st dry =
`136077711/6250000` metric tonnes. The C111 fixture gives ASPs of $17/st and $22/st, a matched price change of
−$1/st, and contribution falling from $440,000 to $160,000. Tests check posted cents, reciprocal rate
restatement with unchanged money, fractional ticket splitting, ordering, and every price-axis refusal.

This layer does not implement `CustodyMass` (BD-028), custody journals, sieve-series crosswalks, SSD methods,
source qualification or registry admission. A card's references do not prove the underlying evidence.

## Evidence cuts and pinned calendar mappings

`TemporalStamp` keeps valid interval, observation, first availability and journal position separate.
`EvidenceCut` binds world, valid time, witnessed knowledge cutoff, recorded head, pinned calendar, source
cut and completeness into a domain-separated canonical digest. Decoding recomputes the identity. Selection
requires valid-time inclusion, witnessed availability no earlier than observation and no later than the
knowledge cutoff, and exact frame/sequence membership at the selected head. Sequence equality alone cannot
admit a different journal fork. Superseded records remain queryable at their earlier valid-time cuts.

Unknown or inconsistent time evidence refuses with 205 (exit 8). Partial cuts can report individual
eligibility, but `require_complete` refuses unknown/partial completeness with 309 (exit 4). The membership
projection and witness references are supplied inputs; authenticated journal membership is BD-009's job.

`SiteCalendar` checks a contiguous pinned sequence of UTC-offset periods. Mapping a local civil coordinate
requires a calendar witness and explicit fold for an ambiguous local time. Gaps, missing coverage and
unwitnessed mappings refuse with 205. Outputs retain calendar, timezone revision, offset and resolved fold.
A calendar can also pin a site's dated shifts and holidays as named UTC periods. They must lie inside the
mapping and must not overlap; two crews that work at once need two calendars. `status_at` answers on shift,
holiday or off shift. It refuses with 205 without a witness, without pinned shifts or outside coverage, because
unknown hours are not closed hours. A night shift across the autumn clock change counts its nine real hours.

This module does not fetch a timezone database, infer holidays/shifts, read a host clock or authenticate
calendar evidence. A time that an agent writes on its own record never makes it available. The two DST
occurrences, late recovery and superseded approval have executable controls; time-zone display shifts preserve
UTC selection.

## Identity and deterministic kernel controls

Opaque identifiers preserve case and exact Unicode identity while rejecting empty, whitespace or control
inputs, including during decoding. Typed `WorldRef` retains the required Sim run/world, Replay cut, Shadow
tenant/grant, or Reality public-cut identities; possession of an identifier grants no authority.

`KernelCtl` is immutable and carries logical `AggTime`, calendar and namespace references, positive exact
compute ceilings, tie-break policy and an explicit execution profile. Serial reference execution requires
one thread, including on decode. `ThreadVariant` is ineligible for certification and confirmation.
Exogenous draw identity depends only on namespace, realization, process, entity, opportunity and slot;
policy/exogenous namespaces remain separate even when their strings match. Call order, host scheduling
and `AggTime` sequence cannot change an exogenous counter identity.

These are validated descriptors, not an RNG, Philox mapping, compute-budget charging engine or admitted
parallel implementation. Referenced receipts require resolution by runtime admission. BD-004 and its
independent gate remain open until their complete acceptance evidence exists.

## Checked mass claims and absence

`ClaimScope` binds exact world identity, measurand, family/operator or rule/comparator, method edition,
support, evidence cut, counted flow and physical basis. `PopulationManifest::resolve` verifies canonical
member content against the expected digest supplied by the evidence reader. It rejects empty populations,
duplicate activity and self-superseding revisions. Activity identifiers must already be resolved business
identities at the cut; arbitrary document/permit labels cannot establish disjoint activity.

`QuantityClaim::numeric` accepts nonnegative exact mass with a resolved population. `without_value` keeps
unknown, unobservable, conflicted, stale, suppressed, inapplicable, indeterminate or absence states without a
dummy quantity. Claims have private content and no unchecked deserialization or direct serialization path.
`aggregate_quantities` requires compatible scope, grain and basis and disjoint counted activity. Overlapping
revisions refuse with 101 (exit 3). Missing or censored operands refuse the complete numeric sum with 201
(exit 3), stale/conflicted operands with 203 (exit 6), and suppressed operands with 307 (exit 7). Physical and
arithmetic failures retain 102/104. A complete sum never silently drops an unavailable input.

All parents, ancestry and restrictions survive aggregation, including an observed zero contribution. The
evidence classes have no universal ordering: measured/derived inputs produce Derived, identical other
classes retain their class, and incomparable mixtures conservatively produce Assertion. A recipe can only
constrain that result. `project_at_cut` checks the requested scope and resolved cut/world and derives its
instant from that cut. Without all required grants, the projection is opaque Redacted: no identity, amount,
evidence class, calibration status or absence details. Publisher suppression remains withheld even with grants.
For an authorized projection, partial/unknown cut completeness refuses with 309 (exit 4), and an unknown
knowledge cutoff refuses with 205 (exit 8). A partial source roster cannot become an apparently complete sum.

`CalibrationStatus` stands beside the evidence class: `Calibrated { record }`, `HindcastOnly` or
`NotCalibratable`. A source of class `ModelledCalibrated` must name the record of its measured errors, and one
of class `ModelledUncalibrated` cannot; both refuse with 234 (exit 8). A sum carries the statuses of all its
inputs, so a hindcast stays visible in every total built on it, and no status raises a class. The field is left
out of the bytes when nobody stated a status. The module does not open the record or judge the errors in it.

`CategoryClaim::named` takes one name out of a `CategoryList`, the closed list of a publisher or a rule edition,
and refuses any other name with 234 (exit 8). Its `CategoryScope` has no flow and no basis, and no sum accepts
it. The projection gives the name with the id of its list, follows the visibility, scope and cut rules of
`QuantityClaim`, and states no probability. `without_value` keeps the states above, except that an absence record
refuses with 234, because its scope is that of a mass. The module does not check that a list is the publisher's.

A2 requires a digest-resolved search record with matching scope, coverage/effort references, positive exact
effort and unit, sensitivity in (0,1], and a nonempty half-open validity interval. Outside the interval its
effective treatment is A1. A0/A1/A4 contribute no likelihood. A3 retains a native-basis censored interval
`[lower, upper)` and threshold reference, never an exact zero. Invalid witness content/digests refuse with
234 (exit 8). Historical claims are immutable; a later cut requires a new resolved projection.

The claim controls independently specify 25 + 25 = 50 st, a linked replacement giving 23 + 25 = 48 st,
and refusal of the original-plus-replacement 73-st double count. They cover all twelve world/family pairs,
every scope/basis axis, all evidence-class pairs, missing states, confidentiality through nested sums,
observed zero, A2 expiry, A3 censorship, digest mutation, and input-order invariance.
`tests/e2e/bd-006.sh` runs the synthetic `claim_rollup` example through the production API and compares it
with expected values that the script computes itself: the 50/48/73 cases, an open alias, the twelve
world/family pairs, ten absence outcomes, and the uncertainty, bound, coverage, audit and card controls below.

A counted population is named by its members digest (`CountedPopulationRef`). `aggregate_with_aliases` makes
the same checks as `aggregate_quantities` and then looks at aliases, two activity names that the evidence
could neither merge nor tell apart. An alias inside the population bounds the total: at least one input of
each aliased group is real, and at most all of them are. The projection then has no `value`, only bounds and
the part no alias touches, with one `DegradeReason` per alias and exit 4. An input that sums several
activities guarantees nothing for an aliased one, so its lower bound is zero. A withheld projection looks the
same with or without an open alias. A proven double count still refuses with 101.

The caller authenticates sources, expected digests, recipe admission and grants and selects temporally
eligible records. Cut-bound projection does not replace `EvidenceCut::eligibility`. This slice has no global
revision resolver, allocation arithmetic behind a `ReconciledAllocation` mapping, category claims, general
cancellation proofs, claim storage or registered CLI. Finite joint uncertainty and decision admission are
described below. BD-006 and GATE-CLAIM-01 remain open; these operations do not supply independent
verification or operational authority.

### Comparing sales cohorts (C111)

`units::sales::SalesCohort::from_lines` accepts individually identified external shipment
lines with observed prices and variable costs on a common settlement basis. Duplicate activity IDs
within a cohort refuse with 101. Missing strata remain in the raw totals. `SalesCohort::compare`
reports exact quantity-weighted ASP, revenue and contribution for each supplied population.
It computes within-stratum ASPs from summed revenue and mass, then weights their changes by
original matched tons. Both periods report matched tons as a share of their own total.
A stratum needs positive volume on both sides to earn credit. With zero overlap the matched
change is absent. Its price basis is explicitly MatchedCohort whenever a value exists.
A zero-volume cohort cannot supply an ASP (201). The caller establishes comparable strata,
source completeness and common price-date evidence. These are prepared amounts (NotBookedInFA).

## Dated authority and cumulative exposure

`contract::authority` consumes an authenticated, resolved `Charter`, an ordered root-to-leaf `Mandate` path,
an `ActionIntent`, the current authority projection and cumulative exposure of every affected account.
These are trusted inputs from the fenced consumer; the module does not authenticate their signatures,
read a host clock, resolve a registry or persist an effect. The pure validator returns a privately constructed
`AuthorityAdmission` with the exact intent binding, account lineage and resulting cumulative exposures.

A charter fixes the accountable principal, one root mandate, Sim company/world, baseline, objective,
escalation, effective interval and finite authority terms. Every child must preserve that exact world and
charter, name its immediate parent and issuer, and narrow permissions, action classes, clock mask, exact
asset/support pairs, purpose, time and every exposure ceiling. No wildcard or empty scope exists. The path
is bounded to 32 grants, with no duplicates, cycles or omitted root. Current epoch and revocation state
are mandatory for the charter and every ancestor. The authenticated actor and workload must match the leaf.
Record decoding repeats intrinsic checks; decoding a grant does not establish its admission.
Each class retains its §33.4 clock pairs even when a grant contains several classes and clocks.

`authorize` requires the intent's effective instant to equal the supplied current instant, and checks the
source cut, scoped read versions, rule and hold epochs, plan and prior receipt. Unrelated additional read
versions do not invalidate that basis. The domain adapter must require the read keys its operation needs;
core cannot infer mandatory domain inputs. A held or unknown obligation blocks a new effect. Development and
Franchise classes additionally need a resolved approval by a distinct principal, bound to the exact intent
and effective at admission; verification and consumption of that approval remain the caller's responsibility.

Exposures are checked unsigned integer quanta in registered unit/basis definitions. Every limit, debit and
usage vector names exactly the same axes, including explicit zeroes. The charter and every ancestor account
must satisfy `used + new_exposure <= ceiling` without overflow. Sibling use consumes shared ancestor
capacity. The caller derives usage from accepted business transitions; fulfilment cannot recharge a reserved
commitment. This slice supports shared cumulative caps, not exclusive suballocation or delegation amendments.

`authorize_receipt` separately checks present read permission, lineage, scope, actor/workload and current
epochs/time. It neither spends capacity nor requires the old prepared basis to remain current. Consequently,
holds, changed input versions or exhausted budgets do not prevent a currently entitled reader from recovering
an existing disposition. Revoked, expired or missing read authority does. Consumers must call this check on
exact and alias retry paths and bind the returned query to the actual receipt before returning scoped content.

`validate_recorded` checks the recorded lineage, attenuation, identity, effective time, class/clock and
exposure arithmetic without constructing a current-authority projection or returning an admission. It does
not authenticate historical signatures, holds, revocations, signatory approvals or source-read truth.
Historical structural consistency cannot authorize another effect.

The intent binding is domain-separated canonical JSON over every semantic field except transport occurrence.
Changing payload, authority, time, basis, operation or debit changes the binding; changing only occurrence
does not authorize a second business effect. No admission result can be deserialized from request bytes.

Direct synthetic controls in `tests/authority.rs` cover the 60-st/45-minute/8-m³ joint exposure, all ancestor
ceilings, per-axis narrowing at three depths, missing/extra axes, overflow, revoked/expired grants, scoped
staleness, read recovery, reserved signatories, exact encoding and occurrence invariance. Refusals retain the
plan's codes and exits: 301/7 world; 302/6 stale basis; 303/7 unavailable mandate; 304/6 shared ceiling;
305/7 obligation; 307/7 unavailable scope. These operations do not supply an independent gate receipt,
cryptographic custody, external execution authority, a public CLI or complete BD-006/BD-049.01 acceptance.

## Strict registry loader (`fquarry-core::registry`)

DESIGN: WP-02 / BD-007, plan §34.4, §36.4, App. H.1 and ADR-SURF-11. `fquarry-core::registry` is a pure,
zero-I/O typed TOML loader over caller-supplied `&str` or `&[u8]` inputs bounded at `MAX_REGISTRY_BYTES` (8 MiB).
Every versioned registry type implements `VersionedRegistry` (`REGISTRY_ID`, `EXPECTED_SCHEMA_VERSION`,
`schema_version()`), with `#[serde(deny_unknown_fields)]` at every table and row struct.

Loading enforces four ordered checks before returning `LoadedRegistry<T>`:
1. Size bound (`InputTooLarge`) and UTF-8 validation (`InvalidUtf8`).
2. Full TOML 1.0 parse rejecting duplicate keys (`DuplicateKey`), tables defined twice (`DuplicateTable`), and
   malformed TOML syntax (`InvalidTomlSyntax`).
3. Explicit top-level `schema_version` presence (`MissingSchemaVersion`), string typing
   (`InvalidSchemaVersionType`), and exact match (`UnsupportedSchemaVersion`, checked before typed field decoding
   so newer schema versions report `UnsupportedSchemaVersion` rather than `UnknownField`).
4. Strict typed deserialization rejecting unknown fields (`UnknownField`) and schema violations
   (`SchemaViolation`), followed by canonical RFC 8785 JCS serialization and digest computation.

Load failures are typed `RegistryLoadError` values; the loader introduces no new `FQUARRY-REF-*` code.

**`RegistryCutRef` and whitespace/comment rule (DESIGN):** `RegistryCutRef` records `registry_id`,
`schema_version`, and `content_digest` computed as domain-separated BLAKE3-256
(`be_u64(tag.len()) || "fquarry.registry.cut.v1" || jcs_bytes`) over the RFC 8785 JCS UTF-8 encoding of
`{ registry_id, schema_version, body }`. Because the digest commits to canonical JCS of the parsed typed rows:
- whitespace-only, comment-only, and within-table key-order edits are strictly **digest-neutral**;
- any single-byte semantic change in a row value, header, or row array order changes `content_digest`;
- repeated loads of the same semantic document produce identical `RegistryCutRef` digests and canonical bytes.

`ActiveScope` strictly parses `registries/scope.toml` (or explicit milestone fixtures) into `(ScopeMilestone,
bound_verbs, cut_digest)` for INV-SURF-11 route-availability gating.

## Verb registry (`fquarry-core::verbs`)

BD-002, plan §34.3 and §34.7, ADR-SURF-11, FMT-VERBS-1.

- **Input:** the texts of `registries/verbs.toml` and `registries/scope.toml`, at most 1 MiB each and 1,024 rows.
- **Output:** `VerbRegistry`, the rows that are active, bound by the scope and not above its milestone, in the order
  of their ids. An option value above the milestone is left out like a row. `future_verbs` lists the `fquarry` rows
  above the milestone, which only `robot-docs verb` shows, and `missing_bindings` the bound ids without a row.
- **Effective digest:** BLAKE3 over the RFC 8785 JCS bytes of both editions, the milestone, the bindings and every
  admitted row, the rows of `fquarry-verify` and `fquarry-mirror` included. Comments and row order do not change it.
- **Refused as a whole, with the reason as text:** another schema, an unknown or missing field, a repeated id, two
  commands with one path or alias in the same program, an empty or unknown world, a milestone outside M0 to M4, an
  alias of an absent row, an invalid argument schema.
- `VerbRegistry::from_table` takes the parts of a generated table and checks only that its digest is one. Whether the
  table is the one of the registries is what `xtask gen-verbs --check` answers.
- **No claim:** a row says that a command is planned for a milestone and names its gate. It is no evidence that the
  gate passed.

## Refusal catalogue and projection (`fquarry-core::refusal`)

DESIGN: WP-02 / BD-007, plan §§12.4–12.5, §34.4, App. H.1, App. I, ADR-SURF-01..04, INV-SURF-1..3, INV-SURF-11,
and INV-SURF-12. `fquarry-core::refusal::generated` is regenerated byte-stably by `xtask gen-refusals` from
`registries/refusals.toml` (`fquarry.refusals.v1`, loaded through `fquarry-core::registry::load_refusals_registry_str`),
embedding all 143 App. I.3 rows (`RefusalCode::Ref101`..`Ref877`) and pinning `REFUSAL_REGISTRY_CANONICAL_DIGEST`
to the loader's exact `RegistryCutRef.content_digest`.

**One source of codes:** no other module of `fquarry-core` spells a code. `FQUARRY_REF_nnn` constants and `code()`
take it from `RefusalCode`. An error type still states its own exit; `tests/refusal_binding.rs` compares it with the
registry.

**Bound-later remedy row format (DESIGN, INV-SURF-11):** each `[[refusals]]` row in `registries/refusals.toml`
declares:
- `remedy`: the home-section argv template with typed placeholder tokens (e.g., `fquarry gym policy check --artifact <ref> --task <id>` or `fquarry action status --occurrence ID`);
- `remedy_route`: canonical dot verb ID in `registries/scope.toml` required to emit `remedy` (e.g., `gym.policy.check`, `market.fence-audit`, `geo.explain`, `action.status`, `robot-docs.refusal`);
- `remedy_min_milestone`: minimum milestone (`M0`..`M4`) required for `remedy_route`;
- `remedy_scope`: required wire `ScopeKind` (`public_read`, `scoped_read`, `tenant_read`, `sim_mandate`, `owner_action`);
- `remedy_args`: ordered list of `"PLACEHOLDER|KEY|ARG_TYPE"` hole specs in exact left-to-right token order matching `remedy`, with `ARG_TYPE` restricted to `{identifier, digest, path, timestamp, date, window, period, token, exact_number, verb_name, lot_qty_list}` (no free-text type exists);
- `docs`: always `fquarry robot-docs refusal FQUARRY-REF-nnn`.

**Projection rules (`project_refusal`, `project_remedy_template`, `build_refusal_envelope`,
`decode_and_verify_refusal_envelope`):**
- **Milestone and scope gating (INV-SURF-11, §34.4):** if `active_scope.milestone() < spec.remedy_min_milestone`
  or `!active_scope.is_verb_bound(spec.remedy_route)` (for example `601`, `605`, `608`, `701`, `702`, `704`,
  `130`, `206`, and `207` at M0), projection emits `fquarry robot-docs refusal <code>` (with `ScopeKind::PublicRead`)
  when `robot-docs.refusal` is bound, or no `NextAction` otherwise. When the route IS bound, projection omits any
  executable template if `!caller_scope.satisfies_scope_kind(spec.remedy_scope)`.
- **Typed argument substitution (§12.4, §34.4):** placeholders are matched strictly left-to-right against
  `spec.remedy_args` (supporting repeated placeholders such as `--site ID --price-basis ID`). Each value must be a
  validated `TypedRemedyArg` matching the hole's exact `RemedyArgType`, rejecting whitespace, control characters,
  shell/template metacharacters, and leading `-` flag injection. Undeclared or missing arguments fail closed with
  `ProjectionError`.
- **Bounded scope-safe `why` and opaque lower-privilege absence (INV-SURF-12):** `why` is rendered deterministically
  from `spec.statement` and `StructuredReason` (capped at `MAX_WHY_BYTES = 512`), `hint` is capped at
  `MAX_HINT_BYTES = 256`, and `evidence` is filtered per-item against `caller_scope` (capped at `MAX_EVIDENCE_REFS = 32`).
  If `!caller_scope.can_view(reason.required_visibility, reason.compartment)`, projection returns an opaque absence
  (`reason = "opaque_absence"`, fixed `OPAQUE_ABSENCE_WHY`, empty `evidence`, `hint = None`, zero privileged
  arguments or compartment labels) while keeping the registered `code`, `kind`, `exit`, `status`, `retry`, and `docs`.
- **Exit-9 recovery (INV-SURF-3):** `FQUARRY-REF-310`, `-508`, and `-606` carry `RetryClass::ReconcileOriginalIdentity`
  and, when their owning route is bound and in scope, emit only the owning route's read-side status query on the
  original identity (`action.status`, `acct.reconcile`, `gym.confirm.status`).
- **Wire parity (`FQUARRY-REF-491`, exit 8):** `decode_and_verify_refusal_envelope` runs
  `fquarry_wire::envelope::decode_envelope_strict` and rejects any envelope whose refusal code is unregistered or
  whose `exit`, `kind`, `retry`, or `docs` disagrees with its registered `RefusalSpec` with `FQUARRY-REF-491` (exit 8).

No-claims: `fquarry-core::registry` and `fquarry-core::refusal` perform no file I/O, do not authenticate caller
visibility scopes, do not execute CLI verbs, and do not supply an independent BD-013 verification receipt. BD-007
remains open until its independent verification receipt exists.

## Scoped obligation evidence

`contract::obligation` resolves a bounded, complete scope/requirement/assessment roster against an
independently supplied content digest. Each modeled release binds company, Sim world, evidence cut,
exact asset/support, admission instant and the whole action interval. Instrument revision, operator,
site and predicate kind match separately. Effective document status, actual coverage, active holds,
applicability, witnessed availability, source evidence and reviewer presence compose.

Missing scopes, records or witnesses remain `Unknown`; known violations remain `Held`. A known hold
dominates an unknown companion predicate. Both block new release, while unaffected declared scopes
remain clear. Administrative continuance needs its matching coverage state; enforcement discretion
creates no coverage. The digest includes the complete roster, so dropping a required row changes the
binding. Historical resolved evidence remains immutable.

Synthetic tests cover the eight base held cases with unaffected positive controls, all six predicate
kinds, requirement omission, digest mutation, source-time gaps, continuance and scope/window changes.
These are source-consistency controls, not source authentication, regulatory compliance, complete
jurisdiction/training-regime resolution, water-limit arithmetic, duty/repair lifecycle or persisted
assessment history. BD-049.03 and independent GATE-AUTH-03 qualification remain open.

## Finite joint uncertainty and decision claims

`contract::uncertainty` resolves a canonical uncertainty root against an independently supplied digest,
full claim scope, material-input/shared-latent bindings, structural-variant roster and model evidence.
Components perturb checked nonnegative source quantities about a named anchor. Exact affine evaluation
uses the explicitly supplied joint assignments; it never constructs a Cartesian product, assumes
independence, or supplies uniform probability weights. Input and world ordering do not change identity.
The bounded graph admits at most 64 components, 16 latent factors, 4096 worlds and 64 structural variants,
subject also to the canonical codec's byte and structure budgets.

`DecisionClaim::admit` requires exactly one resolved root binding the target claim's identity, complete
physical scope and nominal anchor value. All material source ancestry, model restrictions, source
restrictions and calibration statuses survive zero coefficients and shared-input cancellation. A root whose own
evidence class contradicts its calibration status refuses with 202. Neither admitted roots nor decision
claims have unchecked deserialization or direct serialization paths; their debug views are opaque.

`project_at_cut` checks visibility before scope, numerical and time errors, then applies the existing
complete evidence-cut guard. The authorized projection returns exact finite-set threshold-difference
extrema and world witnesses, strict direction, equality, or opposite numeric signs. A boundary-touching
range cannot become strict dominance. The result always reports `ConditionalOnDeclaredWorlds`;
opposite signs do not establish paired operational feasibility. A complete, explicitly admitted joint
law can supply exact probabilities. Unquantified, contamination and catch-all residuals retain
`Indeterminate` and withhold those probabilities. Even an independently admitted zero-sensitivity
reference leaves the projection `Estimated`, never an upgrade to empirical certainty.

The consumer authenticates model/source evidence, complete input and variant rosters, grants, probability
laws and zero-sensitivity proofs for the exact scope and cut. These operations do not verify those
external proofs, certify continuum or target coverage, infer calibrated probabilities, or authorize an
action. Root inconsistencies use FQUARRY-REF-202 (exit 3); expected-digest failures retain 234 (exit 8).
Existing claim, cut and exact-arithmetic errors keep their codes.

`tests/uncertainty.rs` states finite counterparts of the §8.7 arithmetic: threshold minima +40, -20 and
+20; shared Bernoulli negative mass 1/10 versus 1/100 under a separately admitted independent law;
shared-input cancellation to 3 versus the independent-input range [1,5]. It also exercises missing and
duplicate roots, scope/basis and latent mutations, residual/probability withholding, restricted cancelled
ancestry, exact anchor binding, cut completeness, unknown knowledge time, arithmetic overflow and
transport-order invariance. These are synthetic producer controls; continuous-domain KA-AGG-36
qualification and the independent GATE-CLAIM-01 receipt remain open.

`ClaimAudit::of` counts, over a nonempty set of decision claims, those that admit exactly one valid root and
those that state a stronger evidence class than their root and inputs support. An empty set refuses with 101.

## Bounds, coverage, evaluation designs and shared identities

`contract::bounds` holds the §8.4 bound types. `BoundReceipt::derive` computes the five statuses from an outer
interval, a margin and what the receipt's references resolved to; `check` derives them again and refuses a
receipt that states others with 234 (exit 8). Decoding a receipt does not admit it. An interval counts only
with a feasible witness for the set, every registered variant covered and a verified proof. Sign and size also
need paired feasibility throughout, and a reversal needs feasible witnesses of both signs. A witness outside a
verified interval, listed twice, or offered against proof that nothing is feasible refuses. `Display` prints
the same words as the machine encoding.

`set_coverage` returns exact coverage only when every constraint is exact and a physical-scope proof exists.
One estimated constraint makes the result conditional until an unexpired joint construction reaches its
contract's level. `joint_coverage` computes the union bound exactly; under witnessed independence it multiplies
in 62-bit fixed point with outward rounding. The caller vouches for the failure rates and for independence.

`contract::evaluation` pairs each `EvaluationDesign` with the one kind of evidence it admits: `DeclaredEvaluation`
refuses any other kind with 461 (exit 3), also when decoding. `contract::identity` holds identity-only
references. `authz::obligation` re-exports those it used to define. `tests/single_definitions.rs` fails on a
second definition of any listed name outside the verifier's independent reference copies.

`contract::card_lint` lists every `DecisionCard` field with what it may hold, and no kind can hold a permission
(INV-DEC-1). An unlisted field, an object in place of a reference, or a no-claim flag that is not false fails.
A card names existing reviews, receipts and the plan it proposes only by reference (`ReviewReceiptRef`,
`PlanOfRecordRef`).
`DecisionEvidenceCostGroup::new` needs a criterion. It accepts an expected value of sample information only
under `BayesExpected` with a prior interval, and a regret reduction only under the two prior-free criteria.
`DecisionCard::validate` applies the same rule to decoded cards.

## Finite evidence value and observable policies

`contract::evidence_value::evaluate_finite_evidence` computes exact prior-free regret for a supplied
finite action/world/diagnostic model (BD-040, §27.4). Its explicit `DeterministicObservable` policy
class chooses one action per observable result, shared by every world that can produce it.
`MinimaxExpectedRegret` averages diagnostic noise within each state before comparing worst states;
`WorstRealization` also permits any positive-probability result. Neither infers a world prior or
reports EVSI. `BayesExpected` refuses in this slice.

`no_study_actions` declares the common offered opportunity universe. Result offers may narrow it;
new opportunities created by a study require a richer model. Both policies share the statewise best
lawful offered-action comparator, so an unavailable phantom payoff cannot change regret. An offered
result action must be lawful in every compatible world. No noisy positive test replaces a permit.
Every world and branch explicitly retains the safe fallback. Results after the inclusive exercise
deadline allow only that fallback while preserving forgone opportunity regret. The consumer supplies
common cash-date/horizon payoffs and unconditional study/holding cost; no discounting or branch-specific
delay valuation is invented. The cost is counted once, negative net value survives, and ties retain
no-study. Within a policy class the fallback, then action/outcome IDs, determine stable ties.

All payoffs and costs match the entire `MoneyBasis`, including price axes, scale and rounding.
Values remain `ExactRatio`/`ExactMoney`; optimization never rounds to cents. Every likelihood row
names every world, probabilities sum exactly to one per world, and all-zero outcomes refuse.
Bounds are 64 worlds, 8 actions, 8 outcomes, a consumer policy ceiling at most 16,384, and 1,048,576
policy/world/result arithmetic terms. Bounds precede exhaustive search; budget exhaustion returns
no partial recommendation.

Results retain state regrets, binding worlds, compatible result worlds, eligible actions, a complete
observation policy, exact cost and signed regret reduction. Coverage stays `ConditionalOnDeclaredWorlds`,
with false no-claim flags and no side-effect authority. Test noise can randomize the resulting action
even for a deterministic result map; this is not global optimization over randomized policies.
Sources, hard predicates, diagnostic calibration and roster completeness need consumer admission.

The direct synthetic controls in `tests/evidence_value.rs` derive KA-AGG-26's 200 no-study regret,
10/60 state regrets, 110 cost-inclusive regret and 90 improvement without eliminating either world.
They also cover the stronger adversary, permit/deadline holds, phantom opportunities, cost ties,
fractional values, every money-basis axis, overflow, order invariance and search budgets. The held
BD-040 pilot and its independent GATE-DEC-01/GATE-GYM-06 receipts remain open.

## Range audit of withheld cells and missing meters

`contract::range_audit` computes how closely a hidden number can be worked out from the known ones (BD-019.09,
ADR-DATA-03, KILL-TWIN-1, INV-TALLY-3). A withheld table cell and an unmetered plant flow are both an edge of
unknown value in a network whose node balances are known. Hidden values are non-negative integers. The module is
pure: no file, clock or float.

- `flow_range` returns the exact lowest and highest value of one hidden flow. `upper` is `None` when nothing
  limits it. Node 0 is the outside, the balances sum to zero, and a capacity counts only if the caller gives it.
- `checkable_meters` says which meters the others can check. It needs the drawing and no reading.
- `table_exposure` grades every withheld cell of a two-way table, given every sum released earlier over the same
  source rows. `Exact`: one value is possible. `Narrow`: the possible values span at most
  `ExposureTolerance::REGISTERED`, 20% of the upper end. Everything else is `Wide`.

`table_exposure` returns positions and grades, and no error holds a number, so the audit cannot become the leak.
`flow_range` does return numbers: plant code and audits of our own releases may call it, never on a source's
withheld cells.

`NotTwoWay` refuses known sums that do not split into two families that nest, three-way tables included.
`Inconsistent` means that no assignment meets the totals, as with rounded ones. `TooLarge` is more than 4,096
cells or hidden flows, 8,192 nodes, or 100,000 augmenting steps; it counts steps, never time. A release path
refuses on any `Exact` or `Narrow` cell and on every error, with 252 (exit 7), as `examples/range_audit_case.rs`
does. BD-029 will call it for plant meters.

The release guard `G-DATA-CONF` calls it for tables (BD-019.02): `guards::audit_published_tables` takes the
candidate tables and those released earlier, joins the editions that share a `table_id`, and refuses with
`withheld_cell_exposed` or `withheld_cells_not_auditable`. A cell that one edition prints and another withholds
counts as exposed. A table without a withheld cell passes unaudited. `fquarry data license-check` and
`fquarry data export` reach it through `prior_released_tables` and `candidate_tables`.

No claim: `Wide` covers the sums the caller lists and nothing else a reader may know, such as a producer's own
figure. It does not replace the three-operation floor of California's PRC §2207(g), which `data_contract` checks.
That check compares all totals that share operations, whatever their `scope_key` says. It refuses when the totals
give one operation away. A difference that leaves the sum of two operations is not refused.

## Claims from stored tables (`data_contract::table_claim`)

`table_claims` works out what the accepted rows of one captured file say about a place and time (BD-019.07,
INV-P2, INV-CLAIM-1). It is pure. The caller passes the adoption record, a reader over rows whose digest was
checked, and the source's catalogue row. Several claims take one pass over the rows.

`MEASURES` is the closed list of statements. Each fixes its source, the column that is counted or added, the unit
and the rows that count. MSHA's files give mines and hours, never tons. The tons of a state's file stay
`source_ton_unverified`. A count carries what it counts: `mine_id`, `permit`, `establishment` or `job`.

The two `bls.qcew.crushed_limestone` measures read a count that BLS prints for private employers of NAICS 212312,
crushed and broken limestone. Other stone, sand and gravel have their own industry codes. Exactly one row must
speak for the place and quarter. Establishments are always disclosed. Jobs are those of the quarter's third
month, and a person with two jobs counts twice.

`usgs.mis_conagg.crushed_stone.sold_or_used` and `usgs.mis_conagg.sand_and_gravel.sold_or_used` read the tons that
USGS prints for a state and a year or quarter. The report prints both materials in the same form, so each claim
reads only the stored table with its own title. A store keeps one table of a capture; the other table needs a
second store. The page prints thousands of metric tons. `value` is in metric tons, and `method.printed_in` keeps the
printed unit. The nation is the total that the page prints below the states, so `method.rows_used` is 0. USGS
estimates these figures from a sample of producers and rounds them, and the finding `estimated_by_publisher` says so
with the rounding. `total_not_checked` marks a national total whose states could not be added up, because USGS
withholds or does not survey one of them.

`bls.ppi.wpu1321` reads the producer price index of construction sand, gravel and crushed stone for a month, or the
average of a year. It is an index number, not a price: 1982 is 100, as `method.printed_in` says. BLS prints three
decimals, so `value` counts thousandths of a point and `parts_per_unit` is 1000. The finding `preliminary` marks a
number that BLS may still revise. A footnote other than `P` refuses.

`later_periods_in_file`, for tons and prices, says that the file already had a later month or quarter, so the figure
need not be the one that the publisher printed first.

- `value` is exact and `evidence` is `Derived`. `method` names the columns and contents used and the rows used and
  excluded, and splits a count of mines by industry code. MSHA's canvass of stone includes cement and lime, and
  the codes show how many.
- `support` `US` is every row of a file that names states, the territories included. For jobs and tons it is the
  nation's own figure, which leaves out Puerto Rico and the Virgin Islands, and the finding
  `territories_not_included` says so. In the file of jobs a county is asked for by its five digits, such as `48091`.
  The price index has only `US`.
- A `TableClaim` reads back from its JSON without loss, and an unknown field of the claim, its source or its method
  refuses. `fquarry-ledger` takes the outcome of a forecast from it. `place_name` names the state or nation behind a
  `support`.
- `period` is a year, a quarter such as `2026-Q1` for jobs and tons, or a month such as `2026-11` for prices.
- `as_of` is the capture time by the mirror's own clock. `first_available` is `Unknown`, because an adoption record
  names no outside witness of when the file first appeared.
- A state's file is about one year only if the publisher names that year in the file's address or sheet name, and no
  second year in either.
- A count or a sum picks its rows by words such as a status or a canvass. If a word stands in no row of the whole
  file, the finding `words_not_in_file` names it with its column: the publisher has no such entry, or it writes the
  word in another way and the value lacks those rows. If a column has none of its words, the claim refuses. MSHA's
  list of mines as captured on 2027-01-01 has every word of its claim.
- The split of a count by a column puts an identifier whose rows differ there under the first content in alphabetical
  order.
- `findings` lists what a reader must know: rows not accepted, possible duplicates, repeated identifiers, rows
  without a state, words that the file does not have, a year or quarter that was not over at the capture, a
  publisher's own estimate, a printed total that was not checked, and one that differs from its rows. None of them
  was repaired, and none changes the value.

| Refusal | When |
|---|---|
| FQUARRY-REF-101, exit 3 | Another source, place or period than the measure has, or two claims of different measures |
| FQUARRY-REF-102, exit 3 | The column has another unit than the measure |
| FQUARRY-REF-201, exit 3 | A row that counts holds no number, a withheld one or no identifier; never read as 0 |
| FQUARRY-REF-234, exit 8 | Rows, record and source of different files; a column or all its words missing; a new footnote |

`sum`, `ratio` and `compare` take claims of one measure only. `sum` refuses overlapping places in one period, also
a state and a county in it.

No claim: a count of mines or permits is not a count of quarries, companies or tons, and a state's total is what
its operators reported. Tons that USGS estimated were not measured, and a later report may revise them.
