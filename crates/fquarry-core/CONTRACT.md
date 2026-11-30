# fquarry-core — pure domain foundations

DESIGN: WP-02 / BD-005, ADR-CORE-02, plan §§9.3–9.6 and 25.4. This M0 package is admitted by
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
