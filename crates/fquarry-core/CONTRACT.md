# fquarry-core — pure domain foundations

DESIGN: WP-02 / BD-004 and BD-005, ADR-CORE-01–03, plan §§9.1–9.6 and 25.4. This M0 package is admitted by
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
