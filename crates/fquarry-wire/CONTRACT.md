# CONTRACT — `fquarry-wire` (`crates/fquarry-wire`)

Status: BD-003 committed (`43509b9`), BD-017 `steplog` and BD-008 `exchange` added (M0). Not `Implemented` in the plan §0.4 sense until the applicable gates carry independent verification receipts.

## Purpose and Dependency Boundary

`fquarry-wire` is the leaf interchange crate compiled from the same local source into all four Cargo
closures (`main`, `ingest`, `mcp`, `oracle`; ADR-SUB-02, plan §12.4, §36.4).

- **No core or runtime edge:** `fquarry-wire` has ZERO dependency on `fquarry-core`, `fquarry-runtime`,
  or any other local workspace crate (`G-SCOPE-1`, §36.4).
- **Production dependencies (BD-003 + BD-017 + BD-048.01):** `std`, the `serde` family (`serde`,
  `serde_json`), audited `blake3` (added by BD-017 for `fquarry-wire::steplog` hash links, §12.4 DESIGN)
  and audited `sha2` (added by BD-048.01 for `time_anchor` and `commitment_log`).
  BD-008 adds `fquarry-wire::exchange` without adding dependencies or storage effects.
- **Preimage-only signing boundary (§12.4 DESIGN):** `SignedJsonPayload<T>` builds canonical RFC 8785
  JCS UTF-8 bytes and protocol-domain-tagged signing preimages (`be_u64(tag.len()) || tag || jcs_bytes`)
  and carries signatures only as opaque metadata. This crate NEVER signs or verifies cryptographic
  signatures; signing and verification live solely in `fquarry-sealer`, `fquarry-ledger`, and
  `fquarry-verify`.
- **Unsafe code:** `#![forbid(unsafe_code)]`.

## Modules and Owned Contracts

| Module | Format / Standard | Owns |
|---|---|---|
| `exact` | §12.4 decimal-string & ratio codec | `ExactI128`, `ExactU128`, `ExactRatio`, `PosixNanos`, `BoundedCounter` (`±(2^53-1)`), exact `gcd_u128` |
| `canonical` | RFC 8259 / RFC 8785 JCS (§12.4) | `DecodeBudget` (§13.4 bounds), strict bounded JSON parser (rejects duplicate/escaped-duplicate keys at every nesting depth before building maps, rejects negative zero before canonicalization, rejects unpaired surrogates, preserves Unicode scalars), JCS UTF-8 serializer, `SignedJsonPayload<T>`, opaque signature metadata |
| `noclaim` | ADR-SURF-02, L14, OPEN-SURF-1 | Zero-sized false-only `NoClaimFlags` (`size_of == 0`, no setter, no bool constructor), custom strict codec refusing `true`/missing/duplicate/non-bool values, and L14 literal-ban linter |
| `envelope` | `FMT-ENV-1` (`fquarry.envelope.v1`) | `Envelope<T>`, `RefusalView`, `NextAction`, `ExitCode` (`0`, `2..=9`; never `1`), `Status`, `WorldRef`, `WireDigest`, G-ENV-1 status/exit & companion-field validation |
| `fa_intent` | `FMT-FAINTENT-1` v1 (§39.4) | `FaIntentEnvelope` and `PostSlotKey` wire DTOs with `world`/`site` wire projections and decimal-string exact counters (`generation`) |
| `steplog` | §40.3, ADR-VERIFY-05/06 (BD-017) | Hash-linked JSONL `StepRecord` (10 BD-001.01 snake_case fields + `seq` + `prev`), `StepRoster`, `StepLogWriter`, offline `check_log` + `LogDefect` (exit 8 on defect), and bootstrap field-name parity check |
| `exchange` | `FMT-EXCHANGE-1` (`fquarry.exchange.v1`, BD-008) | Context-bound `ExchangeManifest`, explicit `ExpectedParent`, `BodyEncoding`, and strict canonical manifest decoder |
| `corpus::delimited` | `FMT-DIALECT-1` delimited-record syntax | Bounded logical record/field framing, complete raw record slices, source positions, and content-free typed syntax errors; no source policy or I/O |
| `corpus::quarantine_worker` | `fquarry.quarantine-worker.v1` | Input/registry-bound summary protocol and strict reply validation between isolated ingest and main; no raw rows or filesystem authority |
| `hex` | Lowercase hexadecimal | `HexBytes<N>`, `encode_hex`, `decode_hex` |
| `time_anchor` | `fquarry.time_anchor.v1` (BD-048.01, ADR-FCST-02) | `TimeAnchorProof`, `AnchorPolicy`, `ANCHOR_POLICY`, `verify_time_anchor` |
| `commitment_log` | `fquarry.commitment_manifest.v1`, `fquarry.time_evidence.v1` (BD-048.01) | `CommitmentManifest`, `commitment_entry`, `CommitmentLog`, `TimeEvidence` |

## Inputs

The quarantine worker protocol binds SHA-256 of the complete input and of the exact
embedded registry bytes, source/dialect identifiers and requested PII checking. Replies
are limited to 64 KiB and use the existing strict JSON codec (including duplicate-key
and unknown-field refusal). Accepted summaries require matching identities and process
exit, exact row conservation without overflow or dropped rows, zero residual PII,
verified report digest and a canonical `i128` decimal total. ZIP witnesses bind the
original archive and member digests with 64 MiB/128 MiB/1024-entry bounds. Refusals use
only fixed code/exit/guard tuples and bounded reason identifiers. No raw row, member
name, error message, executable authentication or independent admission is conveyed.

The optional `workbook` request carries an exact worksheet/table selection: sheet name,
one-based header/data row bounds, and ordered Excel column identities with exact native
headers and output field names. Strict decoding rejects unknown/duplicate fields; selection
limits are 8 KiB, 256 columns, 250,000 rows and 2,000,000 selected cells. The complete
selection is included in request equality. An accepted workbook response carries exactly one
format-specific witness and exactly the declared number of data rows. XLSX `workbook` evidence
binds archive identity, nonzero worksheet/string digests and bounded XML byte/entry counts.
Native `biff8_workbook` evidence binds the container, Workbook stream and selected worksheet
digests, a stream of at most 32 MiB, physical 512-byte sector count and bounded record count.
BIFF8 selections also respect its 65,536-row/256-column coordinate limits. Workbook witnesses
cannot coexist with ZIP-member evidence, and `parsed_ole2_biff8` is true exactly when native
BIFF8 evidence is present. Legacy synthetic BIFF8TBL fixtures do not claim native parsing.
These scope and shape checks do not parse worksheets or certify whole-source completeness.

DESIGN (BD-019.05, repeated tables): `workbook.repeated_tables` selects several tables of one layout below
each other, for XLSX only. Its columns are named by output header, `first_data_row` must follow `header_row`
directly, and the grand-total row must lie below the range. The accepted reply must then carry a
`repeated_tables` report, and without the request it must not. The report is refused unless its tables are in
order and inside the range, the first header is at `header_row`, every difference equals the row sum less the
printed value, the data rows add up to `rows_in`, the rows of all kinds add up to the range, and every
subtotal and grand total that was asked for is there. At most 300 tables fit; the reply limit is 64 KiB. The
report holds row numbers, counts and exact integers, and no source text.

DESIGN (BD-019.03 / ADR-DATA-05, native JSON): the optional `json_table` request declares an RFC 6901
`pointer`, a `record_array`, `arcgis_feature_set` or `bls_series` shape, and an ordered, exhaustive mapping
from native `field` names to `output_header` identities. Strict decoding rejects unknown or
duplicate keys, invalid pointer escapes, repeated native fields and output names that collide
ignoring ASCII case. Selections are limited to 8 KiB, 256 columns and a 1,024-byte pointer with
at most 64 segments; the empty pointer selects the document root. JSON and workbook selections
are mutually exclusive, and the complete selection participates in dispatch identity equality.

An accepted `json_table` witness binds `document_sha256` to the original input, `selected_rows`
to the conserved report count and `selected_columns` to the declared mapping. Rows are bounded
at 250,000, selected cells at 2,000,000, and `null_cells` cannot exceed their product. JSON
evidence cannot coexist with ZIP, XLSX or BIFF8 extraction evidence. Requests and summaries
that omit JSON metadata retain their existing encoding. Native decoding and row values remain
inside ingest; these checks establish neither whole-service coverage nor source admission.

DESIGN (BD-019.06, PDF tables): `corpus::pdf_table` holds the request and the report for one described table on
the pages of a PDF. A selection has at most 8 KiB, 64 pages and 64 columns. Its columns must run from left to right
without overlap, its output headers must be unique, and its totals must name whole-number columns. It excludes
the workbook and JSON selections. An accepted reply is refused unless it names the original document's digest, has
a row count for every page that adds up to `rows_in`, counts every cell of every extracted column, has exactly
the total lines that were asked for, and contradicts none of them. A report with a withheld cell may not give a
difference in any line. A refusal carries a margin report only for the reason `pdf_totals_mismatch`, and then it
must. At most 300 total lines fit. No cell of the table crosses this boundary, only printed totals.

DESIGN (BD-019.07, mirror rosters): `corpus::roster::RosterAgreement` is the `[roster_agreement]` table of
`registries/dialects.toml`. It pins the rosters it describes by path and SHA-256, says which registered dialect
reads an entry whose dialect has another name in the roster, and lists the entries that hold no table, each with a
reason. A frozen roster is never edited, so the difference is recorded here. The types only decode the table.
`xtask registry-check` compares it with the rosters.

- Untrusted or producer-emitted UTF-8 JSON bytes accompanied by an explicit caller-supplied `DecodeBudget`
  (`max_encoded_bytes`, `max_decoded_bytes`, `max_nesting`, `max_keys`).
- Typed DTOs (`Envelope<T>`, `FaIntentEnvelope`, `PostSlotKey`, `SignedJsonPayload<T>`, `ExactI128`,
  `ExactU128`, `ExactRatio`, `PosixNanos`, `NoClaimFlags`) constructed by producers.
- Already decoded UTF-8 delimited text with an explicit separator and `DelimitedBudget`.

## Outputs

- Strict validated DTOs and compact canonical RFC 8785 JCS UTF-8 byte vectors.
- Domain-separated signing preimage bytes (`be_u64(tag.len()) || tag || jcs_bytes`) for external
  signers/verifiers.
- Typed `WireError` values carrying `FQUARRY-REF-491` (exit `8`) on JSON/DTO wire validation failure.
- Logical delimited records or `DelimitedError` syntax/budget failures; quarantine consumers
  map these errors to their existing `FQUARRY-REF-261` refusal.

## Invariants and Guards Enforced

- **INV-SURF-1 / G-ENV-1 (§12.5):** Every admitted `Envelope<T>` satisfies `schema == "fquarry.envelope.v1"`,
  valid `NoClaimFlags` (all required false-only flags present and `false`), valid `ExitCode` (`0` or
  `2..=9`; `1` is unrepresentable), exact `Status`-to-`ExitCode` agreement (`CommittedSim` restricted to
  `WorldRef::Sim`), and valid companion fields (`refusal` absent on exit `0`, present on refused exits,
  non-empty `next_actions` on exit `9`).
- **ADR-SURF-02 / Lesson L14:** `NoClaimFlags` is zero-sized (`size_of == 0`) with no setter or value
  constructor; the six flag names appear as string literals solely inside `crates/fquarry-wire/src/noclaim.rs`.
- **ADR-SURF-04 (§12.4):** Exact `i128`/`u128`/ratio/POSIX-ns integers travel strictly as canonical
  base-10 strings; `ExactRatio` enforces `den > 0`, canonical `0/1`, and `gcd(|num|, den) == 1`;
  duplicate keys (including escaped forms) at any nesting depth, unpaired surrogates, numeric negative
  zero, unknown fields, and budget overflows fail before map construction.

## Refusals

| Code | Exit | Trigger | Next Action |
|---|---:|---|---|
| `FQUARRY-REF-491` | 8 | Wire validation failure: malformed JSON, duplicate key, negative zero, invalid decimal string or non-canonical ratio, bad timestamp, unknown field/version, invalid `NoClaimFlags`, exit `1`, status/exit mismatch, or budget exceeded | `fquarry robot-docs refusal FQUARRY-REF-491` |

`FQUARRY-REF-492` (exit `2`, CLI usage) is NOT owned here; `BD-002` emits it and `BD-007` registers it.
Example envelopes may carry `FQUARRY-REF-492` and other Appendix I.3 codes purely as envelope data.

## Step-Log Contract (BD-017, §40.3, ADR-VERIFY-05/06)

- **Schema & bootstrap field-name parity:** Every `StepRecord` serializes the exact 10 snake_case
  bootstrap smoke-log fields established by BD-001.01 (`run_id`, `step`, `world`, `command`,
  `argv_digest`, `exit_code`, `refusal_code`, `duration_ms`, `output_digests`, `detail`) plus `seq`
  (contiguous canonical base-10 string starting at `"0"`) and `prev` (64-lowercase-hex BLAKE3-256).
  Unknown top-level fields, duplicate keys, exit code `1`, and exact integers encoded as JSON number
  tokens are refused with `FQUARRY-REF-491` (exit `8`).
- **Hash-link chain & genesis:** `prev` on record `seq = k > 0` equals BLAKE3-256 over the RFC 8785
  JCS UTF-8 bytes of record `k - 1`. Record `seq = 0` links to `genesis_prev(run_id, roster_digest)`,
  which is BLAKE3-256 over the compact RFC 8785 JCS object
  `{"roster_digest":"<64-hex>","run_id":"<run_id>","schema":"fquarry.steplog.genesis.v1"}` where
  `roster_digest` is BLAKE3-256 over the declared `StepRoster`'s canonical RFC 8785 JCS UTF-8 bytes.
- **Writer guarantees:** `StepLogWriter` assigns contiguous `seq` from `0`, refuses undeclared or
  out-of-order steps before writing bytes, encodes each record to canonical RFC 8785 JCS JSONL, and
  flushes after every record.
- **Offline checker & exit code:** `check_log` detects `Gap`, `Reorder`, `Duplicate`, `BrokenLink`,
  `Truncated`, `ExtraStep`, and `NonCanonicalEncoding` with the first failing `seq`; the CLI checker
  exits `0` on a valid log and `8` on any defect.
- **Verifier independence (ADR-VERIFY-06):** `fquarry-verify` (BD-013) MUST NEVER link `check_log`.
  The independent verifier implements its own step-log verification against its own verifier-owned
  step roster (tested by GATE-SCOPE-01 negative control N12).

## Exchange Manifest Contract (BD-008, §13.4)

`ExchangeManifest` retains schema, exact decimal-string byte count (within u64), full body digest,
purpose, evidence-cut reference, explicit parent, producer and source-access references. `body_encoding`
distinguishes opaque original bytes from already canonical JSON. The codec checks identifiers, version,
required fields and budgets without resolving sources or performing I/O.

`decode_exchange_manifest` requires both canonical JSON and exact equality with the validated DTO's
canonical reserialization. Positional arrays and alternate unit-variant payloads cannot give one manifest
multiple content addresses. Storage consumers separately verify the body's hash/length and compare every
context field against an independently supplied expectation. The local CAS and its filesystem controls
live in `fquarry-ledger`; this codec supplies neither access authorization nor a durability receipt.

## Delimited Record Syntax (BD-019.03, FMT-DIALECT-1)

`corpus::delimited` decodes quoted separators, doubled quotes, embedded newlines,
LF/CRLF/CR record endings and an initial UTF-8 BOM in one pass. It emits blank logical
records, preserves trailing empty fields, and does not create an extra record from the
last terminator. Each result borrows its complete raw record and carries a logical
ordinal, physical start line and byte range. Invalid quote placement or an unterminated
quoted field terminates the iterator with a content-free error.

That is `QuoteRule::Rfc4180`, the default. `QuoteRule::PublisherUnescaped` (BD-019.04) is for a
publisher that wraps text in quotes and leaves the quotes inside as they are:

- DERIVATION. A record of W cells has W - 1 separators. If it has exactly that many, there is one
  way to split it, so no cell holds a separator and every inner quote is text. W is the width of the
  first record. Any other count has more than one reading, and refuses.
- A record ends at the first CR or LF, which must be the dialect's `line_ending`.
- A cell has no quote, or one outer pair that is removed. The text inside is kept byte for byte, and
  `""` inside it stays two characters.
- `DelimitedRecord::rejoined` rebuilds the record from its decoded cells.

The caller supplies byte, field and record limits. Defaults permit 256 MiB decoded
input/record bytes, 1,048,576 fields per record and 16,777,216 records; all exceed the
existing CLI local-input capacity. The iterator retains only its current decoded record.
The codec performs no file access, archive/workbook extraction, character-set conversion,
header normalization, PII filtering, source qualification or subtotal classification.
Those operations remain in the existing consumers. The shared synthetic fixtures bind
both quarantine consumers to identical known-answer reports and canonical digests.

## Outside Proof of Time (BD-048.01)

DESIGN (ADR-FCST-02). `verify_time_anchor` takes a proof and a policy and returns an upper time bound,
or refuses with a `WireErrorKind` of its own for each rule. It uses no network, clock or file.

- The steps lead from the SHA-256 of a manifest to the Merkle root of the first of 13 linked block
  headers. Every header meets its own proof-of-work target, and no target is easier than
  `ANCHOR_POLICY` allows. Step and header counts are checked before anything is hashed.
- The bound is the median time of headers 1 to 11 after the anchor. It is wrong only if 6 of those 11
  miners stamped their blocks early.
- The floor in `ANCHOR_POLICY` is a quarter of the difficulty of 2026-12-22. Raising it later never
  affects a stored proof's bytes, but it can refuse an old proof: change it only with a new dated note.

No-claims: the check does not return the block height, gives no lower bound, and does not show that the
headers belong to the longest chain. It shows that somebody spent the work.

`CommitmentLog::read` refuses an edited, reordered, repeated or missing line. Lines missing from the end
leave a valid shorter log, which only a comparison with an earlier copy shows. "This was the only
forecast" can be claimed from the first public push that contains the entry, not from its time proof.

## What `fquarry-wire` Does Not Claim (§12.6)

- A schema-valid envelope certifies its shape and disposition only.
- Authority, mandates, evidence sufficiency, real-world clearance, cryptographic signature validity,
  and receipt completeness are properties of their own verified contracts outside `fquarry-wire`.
- All six no-claim flags render `false` unconditionally; no `fquarry-wire` payload ever authorizes
  execution or asserts regulatory compliance, reserve disclosure, geotechnical sign-off, source
  qualification, or competition-law clearance.

## Explicit unavailable read metadata (BD-024.01)

DESIGN (ADR-SURF-15, INV-SURF-13): `EvidenceCutView` keeps the six existing JSON keys,
with nullable identifiers, timestamps and lag. A metadata-only command or a failure before
a read emits `completeness = "Unavailable"` and five explicit nulls. It must not invent an
epoch, source watermark or zero freshness lag. A served cut requires both its identifier
and the actual committed head; individual time/lag fields may remain unknown.

Existing concrete FMT-ENV-1 values retain their exact JSON encoding and remain readable.
Missing keys, empty supplied identifiers and an unavailable cut carrying any attested field
are refused with FQUARRY-REF-491. The boundary tests are
`tests/read_cut_absence.rs`; these tests assert wire compatibility and absence semantics,
not source authentication or independent completeness.
