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
This module does not fetch a timezone database, infer holidays/shifts, read a host clock or authenticate
calendar evidence. The two DST occurrences, late recovery and superseded approval have executable controls;
time-zone display shifts preserve UTC selection.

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
evidence class or absence details. Publisher suppression remains withheld even with grants.
For an authorized projection, partial/unknown cut completeness refuses with 309 (exit 4), and an unknown
knowledge cutoff refuses with 205 (exit 8). A partial source roster cannot become an apparently complete sum.

A2 requires a digest-resolved search record with matching scope, coverage/effort references, positive exact
effort and unit, sensitivity in (0,1], and a nonempty half-open validity interval. Outside the interval its
effective treatment is A1. A0/A1/A4 contribute no likelihood. A3 retains a native-basis censored interval
`[lower, upper)` and threshold reference, never an exact zero. Invalid witness content/digests refuse with
234 (exit 8). Historical claims are immutable; a later cut requires a new resolved projection.

The claim controls independently specify 25 + 25 = 50 st, a linked replacement giving 23 + 25 = 48 st,
and refusal of the original-plus-replacement 73-st double count. They cover all twelve world/family pairs,
every scope/basis axis, all evidence-class pairs, missing states, confidentiality through nested sums,
observed zero, A2 expiry, A3 censorship, digest mutation, and input-order invariance.
The synthetic `claim_rollup` example and `tests/e2e/bd-006.sh` execute the 50/48/revision-refusal workflow,
opaque suppression and cut-bound A2 expiry through the production API.

The caller authenticates sources, expected digests, recipe admission and grants and selects temporally
eligible records. Cut-bound projection does not replace `EvidenceCut::eligibility`. This slice has no global
revision resolver, reconciled allocation, unresolved-alias degraded result, category claims, general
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
physical scope and nominal anchor value. All material source ancestry, model restrictions and source
restrictions survive zero coefficients and shared-input cancellation. Neither admitted roots nor decision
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
transport-order invariance. These are synthetic producer controls; full BD-006, continuous-domain
KA-AGG-36 qualification and independent GATE-CLAIM-01 remain open.
