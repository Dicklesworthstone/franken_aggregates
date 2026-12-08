# `fquarry-ingest` Contract (WP-08 / BD-019.03)

- **Closure:** `ingest` (second and final counted crate under the M0–M1 two-crate ingest ceiling, alongside `fquarry-mirror`; `INV-SCOPE-1`, `ADR-SUB-02`).
- **Allowed dependencies:** `fquarry-mirror` (same closure), `fquarry-wire` (leaf wire interchange only), and registered standard serialization/hashing/archive crates. Never depends on `fquarry-core`, `fquarry-ledger`, `fquarry-runtime`, `asupersync`, FrankenSim, or `franken_accounting`.
- **Exchange boundary:** Crosses into `main` strictly via `FMT-CORPUS-1` (`fquarry_wire::corpus::ValidationCorpusManifest`) and `exchange/` files.
- **Safety:** `#![forbid(unsafe_code)]`.
- **Owned guards & invariants:**
  - `G-DATA-QUAR` (`INV-DATA-4`, `ADR-DATA-05`): strict `FMT-DIALECT-1` (`registries/dialects.toml`) decoding (`FQUARRY-REF-260`, exit 3), `ImportQuarantineRegion` with `Untrusted<Text>` isolation, exact row conservation (`rows_in == rows_accepted + rows_quarantined + rows_excluded`, `rows_dropped == 0`, `FQUARRY-REF-261`, exit 8), structural subtotal tagging (never substring `"total"`), unadjudicated duplicate-candidate preservation, and PII column dropping + residual `>=3`-char token scan (`FQUARRY-REF-265`, exit 7).
  - `G-DATA-MIRROR` (`INV-DATA-3`): CAS adoption of verified mirror payloads by `content_sha256` and `terms_sha256`; every read re-checks both digests with zero silent stand-ins (`FQUARRY-REF-267`, exit 8).
  - `G-DATA-CIRC` (`INV-DATA-5`, `ADR-DATA-04`, `KA-AGG-33`): typed `LineageRole` closure proof covering all 7 dispositions (incl. `Y = X + Z` witnessed residual), unknown-ancestry refusal, and overlapping-path reporting (`FQUARRY-REF-270`, exit 3).
  - `G-DATA-SYNTH` (`INV-DATA-6`, `ADR-DATA-06`): typed absences (`W`/`x`/`D`; zero-coerced refuses `FQUARRY-REF-254`, exit 3) and strict synthetic partition (`synthetic: true`, `RealEntityAnalog`, or oracle `Transferred` artifact refuses `FQUARRY-REF-259`, exit 8 in real gates).
- **No-claim boundary:** These crate routines and fixtures verify ingest quarantine, CAS integrity, and lineage proof structure; they never certify operating skill, investment suitability, reserve disclosure, or independent `fquarry-verify` milestone admission (`PassSelfVerified` stays pending until independent verifier replay).

## Delimited quarantine records

`quarantine_bytes` consumes logical records through the shared, bounded
`fquarry-wire::corpus::delimited` syntax codec. Quoted delimiters, doubled quotes and
embedded newlines survive decoding; BOM and LF/CRLF/CR framing are recognized. Blank
data records are counted and processed. Malformed quote syntax or an empty/duplicate
trimmed, ASCII-case-insensitive header identity refuses FQUARRY-REF-261 before any
successful report. Existing source policy, suppression and structural classifiers stay
in this crate. `QuarantinedRow.row_number` remains the one-based logical data-record
ordinal; codec errors also identify physical source positions without source contents.

Malformed-width PII redaction and residual scans cover the complete logical record,
including embedded newlines. The shared synthetic fixture and standalone integration
tests compare all report fields and canonical digests with the main CLI, including the
one-record/25-ton quoted-newline case. They test parser behavior and do not substitute
for a CAS-pinned real workbook or independent real-source gate verification.

Residual privacy scanning includes typed integers and raw absence tokens, together
with original numeric spellings changed by conversion on PII-bearing dialects. The
complete dropped-token set is checked after all rows are read, so a copied phone
number cannot evade quarantine by becoming an integer or losing a leading zero.

## ZIP tabular containers

For registered `zip_or_text` dialects, quarantine decodes stored or deflated ZIP
members before charset and logical-record parsing. An archive must contain exactly
one regular `.txt`, `.csv`, or `.tsv` file. Directory entries and safe non-tabular
metadata are allowed; multiple tabular files refuse without choosing the first file
or guessing a source member name from its download URL. Plain text remains supported.

A bounded central-directory preflight precedes the ZIP reader, including duplicate
names that the pinned ZIP library would otherwise collapse. Limits are 64 MiB of
archive bytes, 128 MiB per uncompressed member, and 1,024 directory entries; Latin-1
expansion therefore remains within the existing 256 MiB delimited-input budget.
Unsafe paths, symlinks and special files, encryption, unsupported compression,
inconsistent local/central declarations, ZIP64, split volumes, executable prefixes,
and trailing payloads refuse `FQUARRY-REF-261` (exit 8). No archive member is written
to the filesystem. The selected member is read through EOF to validate its CRC32,
and both declared and actual output sizes are bounded and compared.

`QuarantineOutcome.zip_member` records the original archive SHA-256, the extracted
member SHA-256 before charset conversion, member name, byte counts, and directory
entry count. These extraction details do not replace the original CAS object or
alter the durable `QuarantineReportWire` schema and row-report digest. Member names
are untrusted metadata. ZIP input under a workbook dialect refuses explicitly until
a real worksheet decoder is available; it cannot succeed by treating XLSX bytes as
delimited text. ZIP tests build synthetic archives and make no real-source gate claim.

## Supervised quarantine worker

DESIGN (BD-019.03 / BD-011): the `fquarry-ingest` executable accepts one absolute local
file, a registered source/dialect pair, the expected file SHA-256 and the SHA-256 of the
exact embedded dialect registry. It checks the 64 MiB input limit and both digests before
container parsing. Duplicate or unknown arguments refuse without echoing their values.
The worker performs no fetching and writes no extracted members or corpus state.

Only the leaf-wire `fquarry.quarantine-worker.v1` reply crosses back to main: dispatch
identity, row-conservation report, suppression count, an exact integer total, container
flags, and optional archive/member digest and size witnesses. Raw rows, member names,
source-bearing error messages and suggested shell commands do not cross this boundary.
Typed refusals return their registered nonzero exit and a bounded static reason. Main
checks the reply against the dispatched identity and observed process exit before using it.
`fquarry-runtime` owns process supervision, deadlines, bounded output, scrubbing and reaping;
the ingest closure gains no dependency on main, runtime or `asupersync`.

Totals use the first present column in `PRODUCTION_TONS`, `SOURCE_TONS`, `TONS` order,
only over accepted rows. Integer values accumulate with checked i128 addition. A nonempty
selected text value, including an out-of-range integer or unsupported fractional value,
refuses with `FQUARRY-REF-261` and `accepted_tons_value_not_exact_integer`; it never becomes
zero or causes fallback to another column. Sum overflow also refuses. Missing, empty and
typed suppressed cells contribute nothing, with suppression counts retained separately.
This is a native-column total, with no inferred units, suppression reconstruction or
duplicate adjudication.

Residual contact-PII checks cover retained text, rendered integers and raw absence tokens
before a worker summary is formed. A dropped telephone number copied into numeric `TONS`
therefore refuses with `FQUARRY-REF-265` instead of escaping through the aggregate. Existing
malformed-record redaction and residual checks remain in force. Changed numeric spellings
are also retained within ingest until the full dropped-token set is known, so integer
normalization cannot hide a copied telephone's leading zeros from the check.

The worker-process tests cover plain/ZIP report parity, content and registry mismatches,
argument refusal, privacy-safe nonzero responses, exact integer boundaries, invalid selected
values and sum overflow. Their inputs are synthetic. Local-file parsing and a supervision
witness establish neither external source authenticity nor independent corpus admission,
and these controls do not issue a gate `Pass`.
