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
successful report. So does a file without a header line, empty ones included: its table is
missing, while a file with only its header holds zero rows. Existing source policy,
suppression and structural classifiers stay in this crate.
`QuarantinedRow.row_number` remains the one-based logical data-record ordinal; codec errors also identify physical source positions without source contents.

The dialect row's `quote_rule` picks the codec's quoting rule (BD-019.04). It is `rfc4180` unless the
row says otherwise, and only `msha_pipe_zip_v1` says `publisher_unescaped`. An unknown value refuses
the registry (FQUARRY-REF-260, exit 3). Under `publisher_unescaped` a record of the wrong width
refuses the file instead of being quarantined, because it has more than one reading. The outcome
then also carries `unescaped_quoting`: how many cells hold an inner quote, and the SHA-256 of the
file rebuilt from its decoded cells. Main refuses a worker reply whose digest differs from the
original member's, so a cell that lost a byte cannot pass.

The dialect row's `withheld_by_flag` rules are for a publisher that prints 0 for a withheld figure and marks
the row in a flag column (BD-019.04, BLS QCEW). Each rule names the flag, its `withheld` marks, its
`unexplained` marks and the columns that the flag speaks for, spelled as in the file:
- An empty flag leaves the figures as they are, so a printed 0 without a mark is a real 0.
- Under a mark every named cell becomes `Absent` and keeps its printed 0 as the raw token. A `withheld` mark
  gives `AgencySuppressed` and counts in `suppressed_cells_count`. An `unexplained` one gives `NotObservable`.
- The mark itself stays readable as text.
- A mark that the rule does not name, a figure under a mark, or a table with only a part of the named columns
  refuses the file (FQUARRY-REF-261, exit 8) without printing the value. A table with none of them is not
  covered by the rule, and the older check for a zero beside a suppression mark (FQUARRY-REF-254) applies.
- A rule without marks or columns, or one that names a column or a mark twice, refuses the registry
  (FQUARRY-REF-260, exit 3).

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
are untrusted metadata. ZIP input under a workbook dialect requires the explicit
XLSX table selection below; it cannot succeed by treating XML/archive bytes as a
delimited header. ZIP tests build synthetic archives and make no real-source gate claim.

## Explicit XLSX tables

DESIGN (BD-019.03, ADR-DATA-05): registered `xlsx_or_csv` dialects accept actual XLSX
archives through `QuarantineOptions.workbook`. The leaf-wire `WorkbookSelection` names
one exact worksheet, its header row, an inclusive data-row range, and ordered Excel
column coordinates with exact native header text and explicit output identities.
Worksheet name, year, header position, column identity and scope are never guessed.
The parser checks native header values before handing the generated logical records
to the existing suppression, structural subtotal, duplicate and privacy policies.

Every selected row position counts, including absent XML rows, sparse empty cells and
hidden rows. The row-conservation report covers only that declared table range.
`QuarantinedRow.row_number` remains its one-based logical data-row ordinal; the original
worksheet coordinate is `first_data_row + row_number - 1`. Populated cells in selected
rows or the header outside the column mapping refuse, rather than silently disappearing.
Selections cannot be ignored on CSV, tabular ZIP or unsupported workbook containers.

The decoder resolves the selected sheet through OPC workbook relationships and content
types, using the existing ZIP preflight, path, compression, CRC and byte-limit checks.
It accepts Transitional SpreadsheetML with UTF-8 XML, inline/shared/rich strings,
SpreadsheetML UTF-16 text escapes, and native numeric cells. It does not evaluate formulas
or trust cached formula results. Selected formulas, error/boolean/date/cached-string cells,
intersecting merges or conditional formats, unsupported numeric date/percentage/currency/
custom formats, duplicate coordinates, malformed XML, DTDs and external relationships
refuse FQUARRY-REF-261 (exit 8). Known plain numeric formats do not change native units.
A custom format is plain only if its code groups digits and sets decimals, such as `#,##0.0??`.
A listed built-in format is never made plain by its code, and redefining a plain one refuses.

Decimal and exponent integer values are expanded exactly without binary floating point.
Nonintegral or out-of-i128 values remain lexical text, so the existing worker total refuses
them when they occupy a selected production-tons field. Suppression strings remain typed
absences. Free text is quoted losslessly through the shared logical-record decoder, including
embedded delimiters, quotation marks and newlines.

XML parts are limited to 32 MiB each and 64 MiB combined, with one million nodes per part
and depth 64. Decoded strings are bounded, and each selected value reserves its conservative
CSV expansion before a shared string is cloned into a row. The table limit is 128 MiB;
repeated shared-string references cannot amplify a small archive into unbounded row storage.
The request additionally limits selected rows, columns and cells.

Native personal-contact columns cannot be mapped into retained output identities to evade
`pii_drop_columns` (FQUARRY-REF-265). Original numeric spellings are retained privately until
the complete dropped-token set is known; normalized spellings of dropped numeric values
also join that set. Later contact tokens therefore still detect earlier copied integers,
leading-zero/scientific representations and excluded structural rows. These private lexical
values never enter `QuarantineOutcome`, worker summaries or the main closure.

`QuarantineOutcome.workbook` carries the original archive digest, selected worksheet digest,
optional shared-string digest, consumed XML byte count and archive entry count. The full
archive digest binds workbook relationships and styles as well. The worker request binds the
exact selection separately, and no extracted member is written to disk.

FACT (source pin): `roxmltree =0.20.0` has no transitive dependencies in its registry entry;
its immutable source and MIT license bytes are recorded in `franken-stack.lock`. This is
a candidate parser use, with no native target graph or independent admission witness claimed.
Synthetic XLSX and subprocess controls exercise selected-sheet parsing, native headers,
row conservation, exact totals, suppression, privacy, styles, formula refusal and budgets.
Source-specific layout admission and CAS-pinned PA/VA/USGS known-answer qualification remain
separate unfinished work. These tests never substitute for real source
captures or independent GATE-DATA-01/03 verification.

### Repeated tables with subtotals (BD-019.05)

DESIGN: the PA DEP workbook prints one table per county on one sheet, each with its own header and
subtotal. `WorkbookSelection.repeated_tables` reads such a sheet. The caller names the outer row range,
the key column that every data row fills, the whole-number column that the subtotals add up, the columns
that may go on below a data row, an optional output column for the table's title, whether every table
must have a subtotal, and an optional row with the grand total. Nothing is inferred from a word:
`Total Recycling Corp` is an operator.

Each row in the range is exactly one of these. A row that is none of them refuses the workbook with
FQUARRY-REF-261 (exit 8), and so does a merged cell or conditional format that touches rows 2 to 5.

1. Blank: no value, or only spaces.
2. Header: every selected column repeats its declared text exactly. It opens a table. The first one must
   be at `header_row`.
3. Data: the key is filled, the total is a whole number, and there is no formula.
4. Continued: text only in columns that may go on, below a data row of the same table. The text is added
   to that row after a line break. The PA file lists further minerals of a permit this way.
5. Subtotal: the total column holds a formula. It closes the table.
6. Title: text only and no key, outside a table. With `title_column`, exactly one title row between two
   tables must hold a single value, and that value is added to each data row of the next table.

Only data rows enter the row-conservation report. `workbook.repeated_tables` accounts for the others and
gives each table's header row, row count and exact sum, with the subtotal's row, printed value and
difference from the sum. A difference is reported. It drops, changes and repairs no row. The printed value
is the one the publisher's program saved. If the formula is one `SUM` over the total column, its first and
last row are reported as evidence; no formula is evaluated. Titles and other source text do not enter the
report. If no subtotal is required, a total typed as a plain number cannot be told from a data row.

The selection for the captured PA workbook is `tests/fixtures/pa_dep_im_2025_tables.json`. The ignored test
`captured_pa_workbook_adds_up_and_only_potter_county_differs` reads that file on the mirror host, where it
must stay. All other tests build invented workbooks.

## Explicit native CFB/BIFF8 tables

DESIGN (BD-019.03, ADR-DATA-05): registered `ole2_biff8_or_tsv` dialects also accept
native Excel 97–2003 `.xls` containers through the same explicit `WorkbookSelection`.
The implemented subset is CFB v3 with 512-byte sectors and BIFF8 worksheet substreams.
It follows the selected root `Workbook` or `Book` stream and exact BOUNDSHEET identity;
it never searches for delimited text inside binary bytes or guesses a worksheet/year.
CFB and BIFF8 field layouts follow the Microsoft [MS-CFB specification](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-cfb/)
and [MS-XLS specification](https://learn.microsoft.com/en-us/openspecs/office_file_formats/ms-xls/).
No third-party parser dependency, workspace crate or lockfile change is introduced.

The read-only container reader bounds FAT/DIFAT/miniFAT and directory traversal by
physical input size, detects cycles and overlaps among consumed allocation chains,
checks exact stream-chain lengths, and supports ordinary and mini-stream storage.
Directory names never become filesystem paths. Limits are 64 MiB of container bytes,
32 MiB for the Workbook stream, 4,096 directory entries and directory depth 32. The
FAT must cover every physical sector; overallocated tables are allowed only when all
nonphysical tail entries are FREE, and only physical entries enter memory. Unsupported
CFB versions, ambiguous root workbook streams and invalid
allocations refuse before any successful row report.

BIFF8 records are traversed sparsely: declared DIMENSIONS never drive allocation.
The reader accepts Unicode LABEL and shared/rich strings (SST plus CONTINUE with
character-width transitions), NUMBER, RK, MULRK, BLANK and MULBLANK records. Bounds
are 8,224 bytes per record, one million consumed records, 250,000 shared strings and
32 MiB of decoded shared text. Selected table serialization remains limited to
128 MiB, with a conservative byte reservation before cloning a shared value. BIFF8
selection coordinates additionally stop at 65,536 rows and 256 columns.

NUMBER and RK values are decoded directly from their binary significand, exponent,
sign and optional decimal scaling. Only mathematically integral, finite i128 values
are accepted. There is no binary-float arithmetic, rounding, formula evaluation or
cached-value fallback. Fractional, nonfinite and out-of-range numeric cells refuse
`FQUARRY-REF-261` even in ancillary selected columns; supporting exact fractional
measurements requires a later explicit value contract. Date, percent, currency,
custom numeric formats and unsafe style inheritance also refuse. Excel stores its own
currency and accounting formats in every workbook, so a stored format refuses only when a
selected cell uses it or when it redefines one of the plain formats 0 to 4. The native source
ton basis remains unverified and is never silently converted to short or metric tons.

Every selected row remains in the report, including absent records and hidden rows.
Exact native headers and populated unmapped-column checks precede the shared existing
suppression, structural subtotal, duplicate and privacy policies. Selected formulas,
shared/array/table formula ranges, errors/booleans/unsupported cell types, intersecting
merges, conditional-format records and encryption refuse. Legacy value-bearing BIFF
records cannot silently become empty cells under a BIFF8 version declaration. Header
mapping cannot rename a registered personal-contact column into a retained column;
cross-row residual scanning includes the exact normalized binary numeric values.

`QuarantineOutcome.biff8_workbook` records the original container SHA-256, entire
Workbook-stream SHA-256, selected worksheet's BOF-through-EOF SHA-256, stream byte
count, physical sector count excluding the header, and consumed record count. The
dispatch request independently binds the exact selection. The isolated worker emits
these bounded identities and the conservation/total summary, without strings or rows.
`parsed_ole2_biff8` is true exactly when this native provenance is present. Legacy
`BIFF8TBL` test framing remains readable as synthetic tabular input without that flag
or native provenance, and an explicit native selection never accepts that framing.

The shared `tests/fixtures/biff8_workbook.rs` constructs deterministic, synthetic native
CFB and BIFF8 structures with independently specified expected values. Ingest controls
cover normal/mini streams, Unicode continuation, exact integers/RK scaling, explicit
scope and headers, hidden/sparse rows, suppression, structural subtotals, privacy,
invalid allocation/record budgets, formula/style refusal and the real ingest executable.
These controls do not establish that the complete VA publisher workbook layout is
admitted. Mirror-obtained CAS-pinned source captures, the 68,927,119/422 VA known answer,
unit-basis evidence and independent verifier admission remain pending.

## Explicit native JSON tables

DESIGN (BD-019.03, ADR-DATA-05): `QuarantineOptions.json_table` selects a table in
registered `json`, `json_or_html`, `csv_or_json` or `arcgis_json_or_csv` input. Its
RFC 6901 pointer identifies either an array of records or an ArcGIS FeatureSet.
Every selected row must have exactly the explicitly mapped native fields; fields
are case-sensitive and no undeclared or missing attribute disappears. Mapping to
output identities is explicit, and the request binds the choice. Native JSON
without selection refuses instead of being mistaken for a delimited header.
JSON-only dialects cannot accept plain text through the delimited fallback.

The complete document is syntax-checked and duplicate decoded object keys are
rejected, including escaped-equivalent keys and keys outside the selected table.
`serde_json` RawValue retains exact scalar lexemes; numeric tokens never pass
through binary floating point. Decimal/exponent integers expand to checked i128;
out-of-range integers refuse. Nonintegral numbers stay lexical text, with no
rounding or implicit unit conversion. Strings retain decoded whitespace and
quoting, and booleans remain textual values. Nested cells require another table
contract. Explicit JSON null becomes `Absent(NotObservable)` with raw token `null`,
distinct from empty string and zero, and does not increment agency-suppression
counts. Existing suppression, structural subtotal and duplicate-candidate policies
operate on every selected record. Suppression and structural markers use trimmed
semantic comparisons while original free-text and absence spellings stay intact.

ArcGIS dialects require the FeatureSet shape. Only `features[].attributes` are
tabulated; optional geometry is bound by the document digest but is not interpreted
as a spatial claim. An error response, `exceededTransferLimit: true`, a nonboolean
transfer flag, missing attributes or unexpected feature fields refuses, including
error or truncation declarations on enclosing response objects. An absent transfer
flag is accepted because complete ArcGIS responses may omit it. These checks cover
the selected returned response, not pagination across a service, independent
completeness, or whole-source coverage. Original bytes remain the authority for
metadata outside the explicitly selected attribute table.

The `bls_series` shape (BD-019.04) reads a whole answer of the BLS public data API, one row for each value of
each series. The pointer is empty, and the selection must take all eight fields: `seriesID`, `year`, `period`,
`periodName`, `latest`, `value`, `footnotes/code` and `footnotes/text`. So a preliminary value cannot lose its
footnote. A value with several footnotes has one line for each in both footnote cells. Values keep their
printed digits. The answer refuses (FQUARRY-REF-261, exit 8) when its status is not `REQUEST_SUCCEEDED`, when
an object has a field that is missing or not known here, when a series or a period is repeated, or when it has
a message other than BLS's "No Data Available" for a year in which the series has no value.

Native PII field identities cannot be aliased into retained output columns. Dropped
numeric fields contribute both original and normalized spellings to the private
token set; retained numeric spellings remain available until the complete set is
known. Numeric normalization and a later row therefore cannot conceal copied
personal-contact values. Raw values never cross the worker summary boundary.

Input and decoded text are bounded at 64 MiB, the generated table at 128 MiB,
document depth at 64, and document nodes at four million. Strings are at most
1 MiB, selected rows at most 250,000, columns at most 256 and cells at most two
million. Numeric lexemes are at most 256 bytes with exponent magnitude at most
10,000. Every structural, numeric or budget error refuses FQUARRY-REF-261 (exit 8)
with a content-free reason; PII violations use FQUARRY-REF-265 (exit 7).

`QuarantineOutcome.json_table` binds the original document SHA-256 and the selected
row, column and null-cell counts. The tests use synthetic native JSON to check
exact values, row conservation, pointer semantics, response scope, suppression,
nulls, malformed records, privacy and budgets. They establish no live-source,
licence, pagination or independent milestone admission.

## Tables on the pages of a PDF (BD-019.06)

DESIGN: `QuarantineOptions.pdf_table` describes one table, on one page or on consecutive pages of one layout,
for the `pdf_extracted_table` container only. Nothing about the layout is guessed. The caller gives the pages,
how the line above the table begins, how the lowest line of the column headings begins, how the first line below
the table begins, the left and right edge of every column, what a column may hold, and the column in which
every row has exactly one word. Lengths are in hundredths of a point.

**The extractor.** `[pdf_extractor]` in `registries/dialects.toml` pins one external program, `pdftotext` from
Poppler, and the library that decides where words are, each by path and SHA-256. The program is never linked. It
is started for one document with `-tsv`, gets the bytes through a pipe and no environment, and prints at most
8 MiB. Both files are hashed before it starts. A different file refuses with FQUARRY-REF-232 (exit 8), and a
missing one with FQUARRY-REF-235 (exit 5). A nonzero exit or any message on its error stream refuses the
document. `-tsv` is used and not `-layout`, because it gives the place of every word; `-layout` turns places into
spaces, which a second reader would have to guess back.

**Rows and cells.** A word belongs to the column that it lies in completely, and to the row whose middle it
shares within `row_tolerance`. A word between the headings and the end of the table that fits no column or no row
refuses the table, and so does an empty cell. So no row or figure is lost unseen. A column is `integer`,
`decimal`, `code`, `letter` or `label`, and a cell of any other form refuses. A column can be `not_extracted`, for
names that wrap over several lines; its words are counted and left out of the output. `label` and `code` columns
must be registered as text in the dialect, so a code keeps its leading zeros. `no_figure` lists printed marks
that say there is no figure. They become `Absent(NotObservable)`. The dialect's suppression tokens stay agency
suppression, and one mark cannot be both. With `flag`, a mark after a figure stays with it and the cell is text.

**Printed totals.** `totals` says which columns add up to which in every row, whether the last row holds column
totals, and how the page rounds. `src/margins.rs` adds up each such line and compares it with the printed total.

- DERIVATION. A printed figure is off by at most half its unit, so a line's allowance is half the sum of the
  units of its figures, the total included. For `k` addends of one unit `u` that is `(k + 1) * u / 2`. Exact
  figures have no allowance. An error up to the allowance can go unseen, and the report gives the allowance.
- With row and column totals, a wrong figure breaks one row and one column, which locates it (`suspect`).
  `evidence` is then `crossed`: any error in one, two or three figures is seen if it is larger than the
  allowance. Four errors at the corners of a rectangle can cancel, and are not seen.
- `partial`: some figure is in fewer than two such lines. `no_margin_evidence`: nothing was added up.
- A line with a withheld cell is `suppressed_in_margin` and is not added up, because its total less its other
  cells is the withheld figure. In a table with a withheld cell no line gives a difference.
- A line that does not add up refuses the table with FQUARRY-REF-261 (exit 8, `pdf_totals_mismatch`). The
  refusal carries the report. No figure is changed to make a total fit.

The total row is excluded from the accepted rows as a structural subtotal. `QuarantineOutcome.pdf_table` holds
digests, the extractor's identity, rows per page, counts per column and the margin report. Of the table's
figures, it holds only printed totals.

The selections for the captured documents are in `tests/fixtures/`: Oklahoma production by mineral (2025), USGS
Mineral Industry Surveys Table 2 (2026 Q2), and the TxDOT bituminous and concrete quality catalogs (2026). The three
ignored tests `captured_*` in `tests/pdf_quarantine.rs` read the documents on the mirror host, where they must
stay. All other tests use a script in the extractor's place that prints invented words, so they show nothing
about Poppler. `tests/e2e/bd-019.06.sh` runs the pinned program on PDFs with invented figures.

## Adoption and staging (BD-019.07)

DESIGN (ADR-DATA-02, ADR-DATA-05): three commands carry captured files from the mirror to `fquarry`.

`fquarry-ingest import --mirror-dir DIR --store DIR [--run SHA256]` takes over every file that one mirror run captured
and its terms (BD-019.03), also the documents that no dialect reads: `objects/<sha256>`, `terms/<sha256>` and
`records/<source>.json`, which holds the source's last import. Without `--run` it is the latest run. The mirror's whole
chain of runs is checked first, so a missing or changed file there writes nothing, and every stored file is read back
and checked against both digests. The answer names the sources for which the run has no file. The next two commands do
not read the records.

`fquarry-ingest adopt --mirror-dir DIR --store DIR --source ID [--receipt SHA256]` reads one receipt, checks the
file and its terms against the receipt's digests, parses the file with its one registered dialect and stores four
files: `objects/<sha256>`, `terms/<sha256>`, `rows/<sha256>` and `adoptions/<source>/<receipt>.json`. A workbook, a
JSON answer or a PDF also needs the description of its table. Without `--receipt` the latest receipt is used.
Everything is read and parsed before the first write, and the record is written last, so a refusal writes nothing.
Adopting the same receipt again writes nothing. The store cannot lie inside the mirror, which is only read.

The row object is `fquarry_wire::corpus::table_rows`. Contact columns that the dialect drops reach neither the rows
nor the record. Text cells stay `Untrusted`. The object depends only on the file and its parse, so the same file
always gives the same digest. A capture from a loopback address is recorded as `SyntheticFixture`.

`fquarry-ingest stage --store DIR --out DIR` writes the folder that `fquarry corpus build --tier mvc-0` reads, from
the latest adopted capture of every MVC-0 source. It reads every stored file again and checks its digest first, and
replaces `corpus_inputs.json` last, so a refusal keeps the earlier stage. The answer names the sources that were
staged, those of MVC-0 that nothing was adopted for, and adopted sources that MVC-0 does not contain.

Refusals: a missing or changed file, a receipt without a file, or a record in the wrong place is FQUARRY-REF-267
(exit 8); a source without exactly one dialect is FQUARRY-REF-260 (exit 3), and so is a source that
`[roster_agreement]` lists as `not_tabular`, with the reason given there; a usage error is FQUARRY-REF-492
(exit 2). The parser's own refusals pass through.

No claim: the commands show where bytes came from, and the last two that they parse. They do not judge what the figures
mean, and a staged grant repeats the captured terms' digest without interpreting the terms.

## Split proofs (BD-019.03)

DESIGN (ADR-DATA-04, KA-AGG-33): `fquarry-ingest split --input FILE` proves that a calibration and a holdout set are
apart, for the purpose that the file declares. FILE is one JSON object with `split_id`, `purpose`,
`calibration_nodes`, `holdout_nodes` and `lineage_graph`, whose nodes are those of `FMT-CORPUS-1`. The five purposes:

| `purpose.purpose` | Its fields | What it admits besides nodes without a common ancestor |
|---|---|---|
| `independent_physical_validation` | none | nothing |
| `common_physical_driver_contract` | `contract_id` | two instruments on one process, under a named contract |
| `witnessed_residual` | `witness_id`, `x_observed`, `z_actual`, `z_hat` | Y = X + Z, scored on Z only |
| `blocked_sampling_group` | `group_blocked_verified` | nothing: a sampling unit on both sides refuses all the same |
| `shared_error_covariance_carried` | `covariance_carried` | one error stream within one measurement group |

The answer holds the number of nodes, the notes and, for a residual, the score as an exact fraction. Whole numbers
travel as canonical decimal strings (§12.4). `proof_digest` is the SHA-256 of the RFC 8785 form of `split_id`, both
node lists in order, `purpose`, `residual_score` and, for a residual, `residual_witness`.

Refusals: a split that is not proved is FQUARRY-REF-270 (exit 3), and the text names a node or a path of the graph. A
file that cannot be read is FQUARRY-REF-235 (exit 5), and a malformed one FQUARRY-REF-491 (exit 8).

No claim: the proof is about the lineage as declared. It does not check that a declared ancestry is complete, that a
named contract exists, or that covariance really is carried. `fquarry corpus build` and `fquarry corpus audit` know
no purpose. They accept only what `independent_physical_validation` accepts.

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
