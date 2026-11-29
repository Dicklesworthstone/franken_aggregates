# MOR normalizer notes

Run 20261128T193000Z. Pane cod_1.

## Parse results

- All five raw files begin with the expected result marker. Parsed all 48 numbered sections (3, 10, 8, 12, 15) in assignment and provisional-ID order. No unparseable numbered sections.
- Accepted labelled lists, prose fields, typed headings and Markdown tables. Split compound sections by proposition and claim type. Material supplements outside the numbered sections follow the assignment’s numbered entries. Their raw line ranges supply provenance where the source assigned no provisional ID.
- P01 Table 2’s lead-in calls availability “Lever 3”, while its rows and later prose attach availability to plant yield (Lever 1) and direct wear to Lever 6. The ledger uses the named channels.
- P01 uses both $/t and $/st, and juxtaposes cash and standard gross profit, quarterly and fiscal-year data, and annual cash flow and present value. The $150–$700M capital result uses “per year NPV” in the raw text and stays pending reconciliation of the vintage and annualization basis. The thin-margin and low-price yield examples also stay pending arithmetic reconciliation.
- P02 reports some state operator returns in source-reported “tons” with unresolved unit and saleability basis. Named USGS totals are metric tonnes. P03 scenarios explicitly use short tons. P04 legal observations are scoped to the cited text and date.
- Case evidence references use indexed E IDs. Raw URL, file, alias and pinned-source anchors are retained under source_anchors. Source_evidence_refs preserves the expanded references cited in the originating raw section, including wider contextual ranges. Evidence_refs selects IDs for the normalized proposition. Raw anchors and source references carry no additional independence weight.
- All candidates are AUDIT_PENDING. Novelty remains UNASSESSED except the repeated owner contract values, marked CONFIRMED_KNOWN. Repeated input and agent agreement confer no evidentiary upgrade.

## Semantic merges

The canonical claim retains its primary assignment and role. All contributing assignments abstain from auditing the merged claim. Distinct quantities, grains, counterfactuals and source/design claims retain their own records.

| Canonical claim | Merged source | Reason |
|---|---|---|
| C035 | P01-FQ-value-levers-C05 | Same direct producer-cash range and capture formula as C03’s dispatch row. The C05 upper-case exceptions remain separate. |
| C037 | P01-FQ-value-levers-C05 | Same controllable site-energy pool as the C03 energy row, including the whole-site rather than crusher-only denominator. |
| C036 | P01-FQ-value-levers-C05 | Same NWC stock versus annual carry mechanism as the C03 working-capital row. Kept one evidence path per actual source. |
| C011 | P02-SB-twin-identification-C01 | Same published MSHA coal-production field and annual USGS hours-imputation method. The quarterly inheritance and growth implications are separate. |
| C001 | P02-SB-twin-identification-C03 | Same underidentification of individual production from matched hours plus aggregate margins. Retained both the two-metro and county illustrations. Metro-destination flow is separate. |
| C095 | P03-ADV-gym-exploits-C11 | Same immutable opportunity, binding vintage, known-at cutoff, baseline and missingness rules. The independent witness and score-flip counterexample remain separately auditable. |
| C004 | P04-ETH-competition-law-and-licences-C03 | Same owner boundary on autonomous simulated decisions and read-only real-world shadow. P04’s specific pricing and export capability gates are distinct proposals. |
| C016 | P04-ETH-competition-law-and-licences-C10 | Duplicate asupersync wording about Restricted Parties, permission and covered harness use. Cross-stack digest, distribution terms and use/application require separate claims. |

## Provisional to canonical IDs

| Provisional ID | Canonical IDs |
|---|---|
| P00-BASELINE-C01 | C001 |
| P00-BASELINE-C02 | C002 |
| P00-BASELINE-C03 | C003 |
| P01-FQ-value-levers-C01 | C018, C019, C020, C021, C022 |
| P01-FQ-value-levers-C02 | C023, C024, C025, C026 |
| P01-FQ-value-levers-C03 | C027, C028, C029, C030, C031, C032, C033, C034, C035, C036, C037, C038 |
| P01-FQ-value-levers-C04 | C039, C040, C041, C042, C043, C044 |
| P01-FQ-value-levers-C05 | C035, C036, C037, C045, C046 |
| P01-FQ-value-levers-C06 | C047, C048 |
| P01-FQ-value-levers-C07 | C049, C050, C051, C052 |
| P01-FQ-value-levers-C08 | C053 |
| P01-FQ-value-levers-C09 | C054, C055 |
| P01-FQ-value-levers-C10 | C056, C057, C058 |
| P02-SB-twin-identification-C01 | C011, C069, C070, C071 |
| P02-SB-twin-identification-C02 | C072, C073, C074, C075, C076, C077, C078 |
| P02-SB-twin-identification-C03 | C001, C079, C080 |
| P02-SB-twin-identification-C04 | C081, C082 |
| P02-SB-twin-identification-C05 | C083, C084, C085, C086 |
| P02-SB-twin-identification-C06 | C087, C088 |
| P02-SB-twin-identification-C07 | C089, C090, C091, C092, C093, C094 |
| P02-SB-twin-identification-C08 | C095, C096, C097, C098, C099, C100 |
| P03-ADV-gym-exploits-C01 | C101, C102, C103 |
| P03-ADV-gym-exploits-C02 | C104, C105, C106 |
| P03-ADV-gym-exploits-C03 | C107, C108 |
| P03-ADV-gym-exploits-C04 | C109, C110 |
| P03-ADV-gym-exploits-C05 | C111, C112 |
| P03-ADV-gym-exploits-C06 | C113, C114 |
| P03-ADV-gym-exploits-C07 | C115, C116 |
| P03-ADV-gym-exploits-C08 | C117, C118 |
| P03-ADV-gym-exploits-C09 | C119, C120, C121 |
| P03-ADV-gym-exploits-C10 | C122, C123 |
| P03-ADV-gym-exploits-C11 | C095, C124, C125, C126 |
| P03-ADV-gym-exploits-C12 | C127, C128 |
| P04-ETH-competition-law-and-licences-C01 | C129, C130 |
| P04-ETH-competition-law-and-licences-C02 | C131, C132 |
| P04-ETH-competition-law-and-licences-C03 | C004, C133 |
| P04-ETH-competition-law-and-licences-C04 | C134, C135 |
| P04-ETH-competition-law-and-licences-C05 | C136, C137, C138 |
| P04-ETH-competition-law-and-licences-C06 | C139, C140, C141 |
| P04-ETH-competition-law-and-licences-C07 | C142, C143 |
| P04-ETH-competition-law-and-licences-C08 | C144, C145, C146 |
| P04-ETH-competition-law-and-licences-C09 | C147, C148 |
| P04-ETH-competition-law-and-licences-C10 | C016, C149, C150, C151, C152 |
| P04-ETH-competition-law-and-licences-C11 | C153, C154, C155 |
| P04-ETH-competition-law-and-licences-C12 | C156, C157 |
| P04-ETH-competition-law-and-licences-C13 | C158, C159, C160 |
| P04-ETH-competition-law-and-licences-C14 | C161, C162 |
| P04-ETH-competition-law-and-licences-C15 | C163 |

## Material supplements without provisional IDs

| Raw location | Canonical IDs |
|---|---|
| .mor/run-20261128T193000Z/raw/P00-BASELINE.md:11–16 | C004, C005, C006 |
| .mor/run-20261128T193000Z/raw/P00-BASELINE.md:20–21 | C007, C008 |
| .mor/run-20261128T193000Z/raw/P00-BASELINE.md:22–22 | C009, C010 |
| .mor/run-20261128T193000Z/raw/P00-BASELINE.md:23–23 | C011, C012 |
| .mor/run-20261128T193000Z/raw/P00-BASELINE.md:24–24 | C013, C014, C015 |
| .mor/run-20261128T193000Z/raw/P00-BASELINE.md:25–25 | C016, C017 |
| .mor/run-20261128T193000Z/raw/P01-FQ-value-levers.md:24–93 | C059, C060, C061, C062, C063, C064 |
| .mor/run-20261128T193000Z/raw/P01-FQ-value-levers.md:252–270 | C065, C066, C067, C068 |

## Validation layout

The supplied validator first failed the project case layout because it requires exact Evidence Index, Pivotal Unknowns and Source Access headings and finds definitions only under Evidence Index. The original case uses a header table, a discrepancy table and nine distributed evidence tables, plus Pivotal Unknowns (neutral list).

Full normalized validation uses the case and raw copies under the pane scratch mirror below. The mirror appends the required headings and an index of the existing unique evidence rows. Source text, evidence IDs, evidence statements and original line offsets are preserved. The 145 verification-ledger entries cross-check existing rows and are excluded from the appended index. The project case and raw files are untouched. Running the full validator directly on this checkout still requires the case layout to be adapted.

Scratch mirror is /Volumes/SANDISK_SSD/tmp/franken_aggregates_brenner/cod_1/normalize-20261128T193000Z/validation.

The packaged validator is used in the normalized phase. Candidate bytes must match the published ledger. Additional checks cover complete source-ID mapping, canonical ID and batch disjointness, author exclusions and supporting claim references.
## Publication receipt

The packaged normalized validator ran against the candidate using the indexed scratch case. It returned 0 errors and 0 warnings with strict warnings enabled. The candidate was then renamed to MOR_CLAIMS.jsonl, and the published bytes matched the validated scratch copy.

The published ledger has 163 pending claims. The checks found all 48 provisional IDs, eight recorded merges, an acyclic claim dependency graph, resolved case evidence references, and one placement per claim across five batches with the required author exclusions.

Ledger SHA-256 is a3e78515ea6331045987e13b3509b792c7ab5c7118413218a10e64edc8a46819.
