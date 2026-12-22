# Reality check and bridge plan, 2026-12-22

Checked commit: `d5a849b` (main = master = origin). Labels follow AGENTS.md: FACT was observed in this check, DERIVATION
is computed from facts, DESIGN is a choice, HYPOTHESIS is untested. Consumer: the beads listed in §5. Retire this file
when those beads close. Where a bead and this file differ, follow the bead.

## 1. Verdict

The project has a strong evidence and ledger core. It does not yet have a simulator, a twin or a gym.

- FACT: none of the five M1 product crates exists (`materials`, `plant`, `tally`, `market`, `gym`). No production
  kernel for a slate, a stockpile, a haul or a dispatch choice was found.
- FACT: 49 of 57 open M0 beads have comments that mention landed or implemented code (keyword match). Yet 1 bead of 141
  is closed, and no acceptance box is ticked on any bead that is not deferred.
- FACT: the first real public file ever put through the ingest pipeline (MSHA `Mines.zip`) was refused.
- FACT: the intake, retry, refusal, recovery and synthetic economics paths work on the built CLI.

## 2. Vision checklist

| # | Goal | Status | Evidence |
|---|---|---|---|
| GOAL-1 | Bottom-up company simulation, dry mass and water conserved | NOT_STARTED (substrate WORKING) | Exact units, money, journal, reservation cell run; no plant, tally or market crate |
| GOAL-2 | Gym that resists gaming | NOT_STARTED (sealer PARTIAL) | Sealer and 20-probe regression code exist; no `fquarry-gym`, no world, no season |
| GOAL-3 | National and metro twin | NOT_STARTED | Verifier fixtures only; M2 beads are deferred |
| GOAL-4 | Agent surface usable from robot-docs | PARTIAL | 37 M0 verbs have handlers; README flows run; no simulator verbs to operate |
| GOAL-5 | Real use of asupersync and the franken suite; matdb expansion | PARTIAL | asupersync runtime in use; matdb expansion not started |
| GOAL-6 | Public-data lane | PARTIAL, not connected | Mirror captures 35 sources every day; no captured file has reached a claim (§3.2) |
| GOAL-7 | Read-only shadow of real companies | NOT_STARTED | Deferred to M3 |
| GOAL-8 | franken_accounting as book of record | PARTIAL | Synthetic economic projection balances; `NotBookedInFA` |
| GOAL-9 | Operator twin and study platform | NOT_STARTED | Deferred to M2 and later |
| GOAL-10 | Joint design against one cash ledger | NOT_STARTED | Deferred to M2 and later |
| GOAL-11 | Capability reported as completed jobs | NOT_STARTED | No simulator job exists to complete |
| Tape | Prospective forecast record from Day 1 | BLOCKED | No independent witness (OPEN-FCST-1); no live prospective entry |

## 3. What blocks the vision

### 3.1 Nothing can close

136 of the 140 unclosed beads sit behind BD-001.02. Two reasons are still cited, and both are out of date:

1. "No Mac runner." FACT: `fquarry-cli`, `fquarry-verify` and `fquarry-ingest` built for `aarch64-apple-darwin` at
   `d5a849b` on `mac-mini-max` with Rust 1.98.0. The default there is 1.93.1, which fails because `sysinfo 0.40.4`
   needs 1.95. Root cause: `rust-toolchain.toml` says `stable`, so each worker resolves it differently. On the 12 Linux
   workers I could read, `stable` ranges from 1.93.1 to 1.100.1, and 4 of them cannot build the workspace either.
2. "No second OS user for the verifier." FACT: `fqprod`, `fqverify`, `fqsealer`, `fqagent` and `fqauditor` exist on
   `vmi1152480`. I checked the accounts, not a full two-user run.

The scripts that produce the receipts also need work. FACT: 4 of 56 e2e scripts use `e2e-log run`, 18 contain a literal
zero exit code, and 17 call local cargo without `rch`. The last two counts are text matches, not a review.

### 3.2 The real-data lane stops at a report

| Real input | Result today | Cause |
|---|---|---|
| MSHA mines, hours, controller history (T1) | Mines refused REF-261; the other two have the same defect | 526, 7 and 59 cells hold bare quotes inside quoted text; the parser requires RFC 4180 |
| PA DEP 2025 workbook (T3 facts) | Cannot be selected | 66 county tables with repeated headers; a selection has one header and one range |
| OK DOM, USGS MIS, TxDOT CRSQC and BRSQC | No extractor | These are PDFs; the dialects say `pdf_extracted_table`, and nothing extracts one |
| Any accepted row | Dropped | The worker returns counts and one sum; `adopt_from_mirror` is called only by an example |

Quoting is the first MSHA problem, not the only one. FACT: with only the inner quotes neutralised in a scratch copy, the
first 24,000 mine rows were all accepted, but the full 92,167 rows were interrupted at the worker's 30-second limit. That
was a debug build on a heavily loaded Mac. The worker also keeps every accepted row in memory, about 1 GB for this file.
BD-019.04 covers both.

INT-SLICE-001 has the same gap. Its acceptance asks for a captured Week-1 record; the code builds a CSV string in
`int_slice_001_fixture_bytes()`.

The known-answer tests hid this. FACT: the PA, VA and OK fixtures use invented rows sized to hit the published totals
(for example one 103,135,375-ton row, and 421 rows of 163,000). They prove addition, not parsing.

### 3.3 Clocks that cannot be rewound

- FACT: what the mirror captures, it keeps. All 1,976 receipts from 19 daily runs (2026-12-03 to 2026-12-21) are in the
  content store and match their hashes.
- FACT: 59 of 104 roster entries have never been captured. Every BLS source with a URL is blocked by one page (HTTP 403),
  so forecast lane RL-AGG-03 has no snapshot. For `bls.ppi` the data endpoint is `api.bls.gov`; the blocked page is a
  www.bls.gov discontinuation notice registered as its `terms_url`. HYPOTHESIS: correcting that entry is enough.
- FACT: BD-048 has no independent witness. A missed prospective day cannot be recovered.

### 3.4 The first plant model waits on public data

DERIVATION: BD-030.03 (the T0 slate) was the 17th bead in its serial chain, through BD-019, BD-026 and BD-027.01. It needs
only the pure spec-check evaluators and one id type from that chain. With those split out, and one new toolchain bead at
the start of every chain, it is 12th instead of 18th. The full wedge (BD-041) goes from 26th to 27th, so the split starts
the product earlier and does not shorten M1.

## 4. If every open bead were done, would the gap close?

On paper, mostly. Each goal has at least one bead, although GOAL-3, 7, 9, 10 and 11 rest on deferred epics. In practice
no, because these had no bead: the MSHA quoting rule, repeated-table workbooks, PDF extraction, storing accepted rows,
the blocked terms pages, an exact toolchain pin and observed exits in the e2e scripts.

## 5. Bridge plan

Two results define success. They are worth more than any count of closed beads:

- **First real number.** A captured PA workbook goes through production code to a typed claim: 103,947,203 source tons
  over 898 permits, with its support, licence tier and receipt.
- **First quarry run.** `fquarry plant evaluate-slate` changes a crusher setting on a synthetic quarry and shows
  conserved tons moving between products.

The first real number opens a second one cheaply. MSHA's mine and hours files are public domain, so once they parse, the
same path can publish a national count of active stone and sand-and-gravel operations by state, with hours and an
explicit denominator. That is the first honest layer of the twin (GOAL-3), one milestone early. It is a claim about
registered operations and hours, never about tonnage.

### 5.1 Principle: make public tables prove their own parse (DESIGN)

Many public tables print redundant totals. Use them as a checksum, and accept an extraction only when it reconciles.

- **PA (FACT).** 65 of 66 county subtotals equal the sum of their rows. Potter County does not: its formula,
  `SUM(E976:E982)`, covers 7 of its 8 permits. Rows give 128,800 and the subtotal prints 126,800. That omission is the
  whole 2,000-ton difference between 103,947,203 and the printed statewide 103,945,203.
- **MSHA (DERIVATION).** With `|` as the delimiter and a fixed width W, a record with exactly W-1 delimiters has one
  possible split. All rows in the three files meet this, so bare quotes can be kept verbatim without guessing.
- **PDFs (DESIGN).** Check row sums and column sums against the printed margins. One wrong cell breaks exactly one row and
  one column, which locates it. Errors stay hidden only if they cancel in every row and every column, which takes at
  least four wrong cells at the corners of a rectangle with equal and opposite errors. A table with no printed margins
  gets no such proof and must say so.

A mismatch is never repaired silently. It is recorded with its location, as Potter shows.

### 5.1a Option: one daily digest for the witness (DESIGN, deferred)

If the owner wants a witness that signs once a day, each mirror run could write a manifest of its receipts plus the
previous manifest's digest. One signature would then cover a day of captures and forecasts. BD-018.03 describes this and
stays deferred until the owner decides.

### 5.2 Work, in order

| Step | Bead | Outcome | Why now |
|---|---|---|---|
| 1 | BD-001.03 | One exact Rust version (1.100.0) on every worker | Clears the root blocker |
| 1 | BD-001.04 | A clean, tested commit to issue receipts against | Receipts need a green tip |
| 2 | BD-001.02 (existing) | Both candidate builds and a passing smoke log | 136 beads wait on it |
| 2 | BD-019.04 | Real MSHA files parse with zero dropped rows | Smallest real-data win; public domain |
| 2 | BD-018.04 | BLS and other terms-blocked sources captured or ruled out | RL-AGG-03 is empty |
| 3 | BD-019.05 | The real PA workbook parses and reconciles by county | Gives the first real number |
| 3 | BD-019.07 | Accepted rows are stored and become a typed claim | Without it the lane has no output |
| 3 | BD-068.02 | e2e logs record observed exits | Receipts must rest on real runs |
| 4 | BD-027.03, BD-028, BD-030.03 | Custody, spec checks, first slate | First quarry run |
| 4 | BD-019.06 | PDF tables extracted with margin checks | Completes the MVC-0 sources |

Close the bootstrap beads in dependency order as soon as step 2 lands: BD-001, 003, 005, 004, 006, 008, then 013. Their
remaining gaps are in the 2026-12-04 audit comments. Do not add features to them.

### 5.3 Owner decisions

1. **Forecast witness (BD-048).** Choose who signs the Day-1 intake independently of the forecast author, and whether they
   sign once a day (then BD-018.03 starts) or per entry.
2. **BLS access (BD-018.04).** Decide whether to configure a contact User-Agent for BLS, as was done for SEC.
3. **PDF tool (BD-019.06).** Approve `pdftotext` as a pinned external program, or name another.

### 5.4 Stop rules

- If the corrected BLS entry still fails, record the lane as unavailable and move on. Do not try to evade a block.
- If a PDF table cannot be reconciled to its margins, quarantine it. Do not tune the extractor until it agrees.
- If the split does not let BD-030.03 start after BD-028 and BD-027.03, restore the old edge and say so.

### 5.5 Next reality check

Repeat after step 3, or in four weeks. Compare five numbers, all available from existing commands:

| Measure | 2026-12-22 |
|---|---|
| Beads closed on a receipt or an allowed smoke log | 1 |
| Captured real files parsed end to end | 0 |
| Typed claims whose bytes came from the mirror | 0 |
| Live prospective forecasts registered under a witness | 0 |
| M1 product crates with a running verb | 0 of 5 |

### 5.6 Not doing

- No new crates beyond the plan's list, no new dashboards and no new audit framework.
- No rewrite of the M2 to M4 epics. They are split at each milestone, as the plan says.
- No claim that M1 gets shorter. After step 4, re-measure the BD-041 chain from the real dependencies.

## 6. Checks run at `d5a849b`

| Check | Result |
|---|---|
| Mac builds: cli and verify; ingest | Pass on `mac-mini-max` with 1.98.0; 1 dead-code warning (`fold.rs:380`) |
| clippy with the repository's own `stable` channel | Failed on `vmi1167313` before compiling: rustc 1.93.1, `sysinfo` needs 1.95 |
| Mirror history on the host | 1,976 of 1,976 receipts present and intact |
| Proposed MSHA quoting rule on all of `Mines.txt` | 0 cells break the rule; cells re-join to the same bytes |
| Five M0 slices (`xtask slices`) | `all_passed: true`, `PassSelfVerified`, on `hz4` |
| README unit example | 25 st wet at 4% gives exactly 21.77243376 t dry |
| README intake: reserve, retry, status, recover | Free 40, 35 and 4; retry and recovery append 0 frames |
| Second 60-ton reservation; changed payload | REF-304 and REF-306, exit 6, balances unchanged |
| Synthetic fulfilment | 2,500 cents on each side; a retry posts nothing |
| Real MSHA `Mines.zip` through the worker | Refused: REF-261 `characters_after_closing_quote` |
| PA-shaped synthetic workbook with two tables | Refused: REF-261 `accepted_tons_value_not_exact_integer` |
| `corpus build --tier mvc-0 --real-only` | Refused: REF-267, no staged inputs |
| Stable `rustfmt` on 361 `.rs` files | 83 differ |
| MSHA mines with quotes neutralised, debug worker | 2,000, 8,000 and 24,000 rows accepted, 0 dropped; full file REF-532 at 30 s |
| Per-crate tests and clippy with Rust 1.100.0 | **No result.** The build queue was hours long. Last recorded full pass: `a50f157`. Owned by BD-001.04 |

## 7. Correction

An earlier draft of this file said each mirror run destroys the previous receipts. That was wrong. I had read the path
function and not the save function, which archives each receipt first. BD-018.03 and the comments on BD-018.01 and BD-048
were corrected the same day.
