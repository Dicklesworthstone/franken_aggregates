# BD-003 Known-Answer Wire Fixtures (`bd003_fixtures.json`)

Derivations for every exact fixture value in `bd003_fixtures.json` (plan §12.4, §12.6, §39.4, Appendix I.3):

1. **Nine exit-class example envelopes (`exit_class_envelopes`)**:
   - Exit `0`: `Status::Ok`, `verb = "doctor"`, `world = "Reality"`, `refusal = null`.
   - Exit `2`: `Status::UsageRefused`, unknown verb usage error carrying `FQUARRY-REF-492` and next action `fquarry robot-docs tour` (§12.4 exit table, §12.5 DESIGN).
   - Exit `3`: `Status::DomainRefused`, `FQUARRY-REF-102` (App. I.3 exit 3: missing or unregistered quantity basis).
   - Exit `4`: `Status::Degraded`, `FQUARRY-REF-223` (App. I.3 exit 4: forecast promotion requirements unmet) with explicit warning.
   - Exit `5`: `Status::FoundationIoFailed`, `FQUARRY-REF-235` (App. I.3 exit 5: publication durability profile or pre-publication I/O failure).
   - Exit `6`: `Status::ConflictOrStale`, `FQUARRY-REF-203` (App. I.3 exit 6: eligible observations conflict or are stale).
   - Exit `7`: `Status::AuthorizationDenied`, `FQUARRY-REF-301` (App. I.3 exit 7: world effect denied).
   - Exit `8`: `Status::VerificationFailed`, `FQUARRY-REF-491` (App. I.3 exit 8: wire validation failure).
   - Exit `9`: `Status::OutcomeUnknown`, `FQUARRY-REF-310` (App. I.3 exit 9: Sim-local commit status unavailable) with read-side recovery `fquarry action status --occurrence occ-0001`.

2. **Exact round-trips 3/3 (`exact_round_trips`, §12.6)**:
   - `2^53 + 1 = 9007199254740992 + 1 = 9007199254740993` (`ExactI128`).
   - `i128::MIN = -2^127 = -170141183460469231731687303715884105728` (`ExactI128`).
   - `1 / u128::MAX = 1 / (2^128 - 1) = {"num":"1","den":"340282366920938463463374607431768211455"}` (`ExactRatio`, `gcd(1, 2^128 - 1) = 1`).

3. **Decoder rejections 14/14 (`decoder_negatives_14`, §12.6, every case -> `FQUARRY-REF-491`, exit 8)**:
   - `"+1"`, `"01"`, `"-0"`, `"1.5"`, `"1e3"`, `" 1"` (violate canonical ASCII integer grammar).
   - `9007199254740993` (JSON numeric token instead of canonical decimal string).
   - `"170141183460469231731687303715884105728"` (`i128::MAX + 1 = 2^127`).
   - `"-170141183460469231731687303715884105729"` (`i128::MIN - 1 = -2^127 - 1`).
   - `"-1"` as `u128` (negative unsigned).
   - `"340282366920938463463374607431768211456"` (`u128::MAX + 1 = 2^128`).
   - `{"num":"1","den":"0"}` (`den == 0`).
   - `{"num":"2","den":"4"}` (`gcd(2, 4) = 2 != 1`, non-reduced).
   - `{"num":"0","den":"2"}` (non-canonical zero ratio; canonical is `0/1`).

4. **Six parity values (`signed_parity_values_6`, §12.6)**:
   - `2^53 - 1 = 9007199254740991`, `2^53 + 1 = 9007199254740993`,
     `i128::MIN = -170141183460469231731687303715884105728`,
     `i128::MAX = 170141183460469231731687303715884105727`,
     `u128::MAX = 340282366920938463463374607431768211455`,
     and synthetic timestamp `9007199254740993` POSIX ns.
   - Pinned expectations were derived **outside `fquarry-wire`** (ADR-VERIFY-04): RFC 8785 JCS via
     Python `json.dumps(v, sort_keys=True, separators=(",", ":"))` (every key is ASCII and every exact
     value is a JSON string, so this is exact JCS here), BLAKE3-256 via the external `b3sum` CLI.
     - `expected_jcs`: the value's JCS bytes, e.g. `"9007199254740991"` including the quotes.
     - `expected_jcs_blake3`: `b3sum` of `expected_jcs`.
     - `expected_preimage_blake3`: `b3sum` of `be_u64(27) || "fquarry.wire.signed-json.v1" || JCS`
       of `{"body":<value>,"codec":"rfc8785-jcs-v1","purpose":<name>,"schema":"fquarry.parity.v1"}`.
   - `signed_parity_payload` pins the same three facts for the single `gate_surf_02_parity` payload
     whose `body` holds all six values (preimage 410 bytes). Reproduce:
     `jq -j '.signed_parity_payload.expected_jcs' bd003_fixtures.json | b3sum --no-names -`
   - `wire_conformance.rs` and the `signed-bytes` step of `bd003_fixture_cli` (exit 8 on any
     mismatch) compare the candidate against these values.

5. **Sample `FaIntentEnvelope` v1 (`sample_fa_intent`, §39.4)**:
   - Local sample shaped like BD-054's `INT-SLICE-002` outbox intent with `schema = "fquarry.fa_intent.v1"`,
     `world = "Sim"`, wire `site = "site-analog-limestone-01"`, and decimal-string `generation = "1"`.
