# Reality check and bridge plan, 2026-12-22

Checked commit: `d5a849b` (main = master = origin). Labels follow AGENTS.md: FACT was observed in this check, DERIVATION
is computed from facts, DESIGN is a choice, HYPOTHESIS is untested. Consumer: the beads listed in §6. Retire this file
when those beads close. Where a bead and this file differ, follow the bead. Edit rounds are logged in `BEADS_R4.md`.

## 1. Verdict

The project has a strong evidence and ledger core. It does not yet have a simulator, a twin or a gym, and the current
commit is not green.

- FACT: none of the five M1 product crates exists (`materials`, `plant`, `tally`, `market`, `gym`). No production
  kernel for a slate, a stockpile, a haul or a dispatch choice was found.
- FACT: at least six checks fail on `main` (§4.1). One target does not compile, so `cargo test` in the verifier crate runs no
  tests. Another is an M0 exit gate that refuses the repository's own lock file.
- FACT: 49 of 57 open M0 beads have comments that mention landed code (keyword match). Yet 1 bead is closed, and no
  acceptance box is ticked on any bead that is not deferred.
- FACT: the first real public file ever put through the ingest pipeline (MSHA `Mines.zip`) was refused.
- FACT: intake, retry, refusal, recovery and synthetic economics work on the built CLI. All 40 M0 verbs have handlers.

## 2. Vision checklist

### 2.1 Goals

| Goal | Status | Evidence today | First proof that counts | Beads |
|---|---|---|---|---|
| GOAL-1 bottom-up company simulation, conserved | NOT_STARTED (substrate WORKING) | Units, money, journal and reservation cell run; no plant, tally or market crate | BD-055.01: a slate moves tons on a synthetic quarry | BD-026 to 035, 055 |
| GOAL-2 gym that resists gaming | NOT_STARTED (sealer PARTIAL) | Sealer and 20 attack probes exist; no world, no season | GATE-GYM-01 (BD-041) | BD-036 to 041, 060 |
| GOAL-3 national and metro twin | NOT_STARTED | Verifier fixtures only | A count of MSHA operations by state with its denominator (BD-019.07) | BD-045.01, 046.01, 046.02 |
| GOAL-4 agent surface from robot-docs alone | PARTIAL | 40 verbs run; one README example fails (§4.1); no simulator to operate | GATE-ROBOT-01 (BD-043) | BD-024.x, 043 |
| GOAL-5 real use of the franken suite; matdb expansion | PARTIAL | asupersync runtime in use; no aggregates pack | GATE-MATDB-01 M1 (BD-026) | BD-015, 026, 010, 011 |
| GOAL-6 public-data lane | PARTIAL, not connected | 35 sources captured daily; no captured file has reached a claim | 103,947,203 tons from the PA workbook (BD-019.05, .07) | BD-018.x, 019.x |
| GOAL-7 read-only shadow of real companies | NOT_STARTED | Nine partner documents, unreviewed | Evidence Lead review (BD-056) | BD-056, 045.03, 046.03 |
| GOAL-8 franken_accounting as book of record | PARTIAL | Synthetic projection balances; `NotBookedInFA` | GATE-FA-01 with the pinned build | BD-016, 042 |
| GOAL-9 operator twin and study platform | NOT_STARTED | None | GATE-FIELD-01 M2 | BD-045.07, 046.04 |
| GOAL-10 joint design on one cash ledger | NOT_STARTED | None | GATE-QUAL-02 M3 | BD-046.06, 047.02, 047.04 |
| GOAL-11 capability reported as completed jobs | NOT_STARTED | No simulator job exists to complete | The §6.6 report in BD-044 | BD-044, 045.08, 046.05 |
| Forecast tape from Day 1 | BLOCKED | No independent witness (OPEN-FCST-1); 0 live prospective entries | One witnessed live entry | BD-048, 020 |

GOAL-3, 7, 9, 10 and 11 rest mostly on 24 deferred M2 to M4 children. That is the plan's own rolling-wave design, not a
coverage gap. All 161 stage rows of plan §45.3 name a bead that exists.

### 2.2 Anti-goals, non-goals, flagships and bets

| Id | State | Note |
|---|---|---|
| ANTI-1 gameable score | Guard exists, untested in use | 20 probes in BD-023; no score exists to attack |
| ANTI-2 site point estimates as fact | Guard exists | Claim types carry support; no twin output yet |
| ANTI-3 joint pricing, real rivals | Guard exists | 16 wall fixtures in BD-022 |
| ANTI-4 stand-in data toward a real gate | **At risk** | PA, VA and OK fixtures and INT-SLICE-001 use invented rows where a captured record is asked for (§4.3) |
| ANTI-5 overstated process records | **Violated in places** | README says 40/40 exit stages pass their self-checks; §4.1 lists stages that do not |
| ANTI-6 safety by refusing everything | Not reachable yet | GATE-GYM-07 belongs to BD-045 |
| ANTI-7 tenant leakage | Not reachable yet | No tenant data exists |
| NONGOAL-1 to 8 | Respected | No write path to a real system was found |
| FA-1 to FA-5, FP-1 to FP-8 | NOT_STARTED | FA-1 starts with BD-030.03; the others are deferred beads |
| BET-4 real asupersync use | Holding | The runtime is in use; INT-AS-001 has no receipt |
| BET-6 fresh agent from robot-docs | Untested | The tour has 4 steps and never reaches an intake |
| BET-8 `fa --json` as book of record | Untested | Needs the pinned build (BD-015, 016) |
| Other bets | Untested | Each waits on M1 or later |

## 3. The 40 M0 exit stages

No stage has an independent receipt. This table says what stands between each stage and one.

| Stage | Bead | What is missing, beyond the independent receipt |
|---|---|---|
| GATE-SCOPE-01 | BD-067 | Nothing found; its script passes |
| GATE-SUB-STABLE-01, GATE-STACK-USE-01 | BD-066 | Candidate builds. `bd-066.sh` writes "built" as text instead of observing a build |
| GATE-CORE-01 | BD-004 | Script can hide a failure; no duplicate `WorldRef` control |
| GATE-CLAIM-01 | BD-006 | The largest code gap: bound statuses, evaluation types and 8 identity types (BD-006.01) |
| GATE-LEDGER-01 | BD-008 | Fixture table, property tests, 7 of 11 script steps (BD-008.01) |
| GATE-AUTH-04 | BD-009 | `bd-009.sh` fails at its first step on a real defect (§4.1) |
| INT-AS-001 | BD-010, 011 | A timing-dependent test (`supervise_and_lab.rs:425`) |
| GATE-SEAL-01 | BD-012 | Two-user run; `bd-012.sh` passes 13/13 steps with one OS user |
| GATE-VERIFY-01 | BD-013, 068 | Two-user run and offline proof, then collection; `bd-013.sh` passes with one OS user |
| GATE-VERIFY-02 | BD-014 | 15 FACT anchors in the real plan; the fact check runs only on planted copies |
| GATE-VERIFY-03, GATE-FA-01, GATE-MATDB-01 | BD-015, 016, 021.08 | Pinned franken_accounting and FrankenSim builds |
| GATE-SURF-01, GATE-SURF-02 | BD-024 | The three child scripts can hide a failed test |
| GATE-LIC-01 | BD-019.01 | `check-rider` refuses the current lock file (§4.1) |
| GATE-DATA-01 | BD-019.02 | Script not yet run on this commit |
| GATE-DATA-02 | BD-018 | 17 sources blocked on terms pages (BD-018.04) |
| GATE-DATA-03 | BD-019 | No real file parses; accepted rows are dropped (§4.3) |
| GATE-FCST-01 | BD-048, 020 | An independent witness |
| ACCT, CAP, DEP, BLAST, PLANT, TALLY, QUAL, HAUL, DISP, MKT-02, LOGI-01, LOGI-02, TWIN-01, INT-NUM-001 | BD-021.x | Scripts assert their exit codes instead of recording them (BD-068.02). QUAL also needs real TxDOT bytes |
| GATE-WALL-01, GATE-GYM-03 | BD-022, 023 | Two-user run |
| GATE-LEDGER-03, GATE-VERIFY-04 | BD-058, 057 | Scripts not yet run on this commit |

## 4. What blocks the vision

### 4.1 `main` is not green

| Failure | Evidence | Cause | Owner bead |
|---|---|---|---|
| The workspace does not compile for all targets | `cargo test -p fquarry-verify` stops with 3 type errors and runs no test | The example `gate_geo_04_case.rs` (lines 123, 125, 191) uses field types that never existed. It landed on 2026-12-13 (`e3abd74`), after the last recorded full test run. `bd-052.sh` needs it | BD-001.04, 052 |
| The licence gate refuses the repository | `bd-019.01.sh` exits 8: `check-rider resolve` returns REF-269 | `zip`, `roxmltree` and `serde_json` were added to `franken-stack.lock` on 2026-12-08 and 12-13 and not to the verified list (`rider.rs:360`). The unit test at `rider_unit.rs:574` checks the same file, so it must fail too (DERIVATION) | BD-001.04 |
| The replay verifier invents an evidence cut | `bd-009.sh` stops at its first step | Refusals carry `cut_id: "offline-verify-cut"` and a made-up head (`verdict.rs:1004`, `:1017`, `:1109`). The wire contract says a pre-read failure must not name a cut | BD-009, 001.04 |
| Clippy, 1.100.0 | 12 warnings in 5 crates of the main closure: ledger 4, core 3, wire 2, runtime 2, cli 1. The gate runs with `-D warnings`, so each is an error | Mostly new lints. `gate_geo_04_case.rs` cannot be linted until it compiles; the ingest closure was not linted | BD-001.04 |
| README JSON-table example | Exit 7, REF-301 | A pointer such as `/records` is treated as a file path (`supervise.rs`, `is_scalar_value_flag`). The four tests that cover this route are marked `#[ignore]` | BD-019.08 |
| Plan fact check | `plan_lint.py --check-facts` exits 8 | 14 FACTs without an anchor and 1 undated URL | BD-014 |

These share one cause. **A check that never meets the real thing cannot fail.** The two scripts were landed without being
run (the BD-009 comment says so), the example was landed without being compiled, the four tests are ignored, the fact check sees only planted copies, and the ingest
fixtures use invented rows. BD-068.02 now covers this class: every e2e script runs on the current commit, and every check
runs at least once on its real target.

### 4.2 Nothing can close

136 of the 140 unclosed beads sat behind BD-001.02. Two reasons are still cited, and both are out of date:

1. "No Mac runner." FACT: `fquarry-cli`, `fquarry-verify`, `fquarry-ingest`, `fquarry-sealer` and `xtask` built for
   `aarch64-apple-darwin` at `d5a849b` on `mac-mini-max` with Rust 1.98.0. The default there is 1.93.1, which fails because
   `sysinfo 0.40.4` needs 1.95. Root cause: `rust-toolchain.toml` says `stable`, so each worker resolves it differently.
   On the 12 Linux workers I could read, `stable` ranges from 1.93.1 to 1.100.1, and 4 cannot build the workspace.
2. "No second OS user for the verifier." FACT: `fqprod`, `fqverify`, `fqsealer`, `fqagent` and `fqauditor` exist on
   `vmi1152480`. I checked the accounts, not a full two-user run.

The Mac now refuses new builds because its system disk is nearly full (about 21 GB free), and one Linux worker
(`vmi1153651`) fails source setup for this repository every time. Both are for the owner to fix.

### 4.3 The real-data lane stops at a report

| Real input | Result today | Cause |
|---|---|---|
| MSHA mines, hours, controller history (T1) | Mines refused REF-261; the other two have the same defect | 526, 7 and 59 cells hold bare quotes inside quoted text; the parser requires RFC 4180 |
| PA DEP 2025 workbook (T3 facts) | Cannot be selected | 66 county tables with repeated headers; a selection has one header and one range |
| OK DOM, USGS MIS, TxDOT CRSQC and BRSQC | No extractor | These are PDFs; the dialects say `pdf_extracted_table`, and nothing extracts one |
| ArcGIS and other JSON tables | Refused REF-301 at the supervisor | §4.1 |
| Any accepted row | Dropped | The worker returns counts and one sum; `adopt_from_mirror` is called only by an example |

Quoting is the first MSHA problem, not the only one. With the inner quotes neutralised in a scratch copy, the first 24,000
mine rows were all accepted, but the full 92,167 rows hit the worker's 30-second limit. That was a debug build on a loaded
Mac. The worker also keeps every accepted row in memory, about 1 GB for this file. BD-019.04 covers both.

INT-SLICE-001 asks for a captured Week-1 record; the code builds a CSV string in `int_slice_001_fixture_bytes()`. The PA,
VA and OK fixtures use invented rows sized to hit the published totals (for example one 103,135,375-ton row). They prove
addition, not parsing.

FACT, and a warning for every count: MSHA lists 389 active or intermittent stone and sand-and-gravel mines in
Pennsylvania; the state workbook lists 898 permits. Potter County has 1 and 8. Permits are not mines. A claim must name the
kind of thing it counts, and neither list can serve as the other's denominator until records are linked.

### 4.4 Clocks that cannot be rewound

- FACT: what the mirror captures, it keeps. All 1,976 receipts from 19 daily runs (2026-12-03 to 2026-12-21) are in the
  content store and match their hashes.
- FACT: 59 of 104 roster entries have never been captured. Every BLS source with a URL is blocked by one page (HTTP 403),
  so forecast lane RL-AGG-03 has no snapshot. For `bls.ppi` the data endpoint is `api.bls.gov`; the blocked page is a
  www.bls.gov notice registered as its `terms_url`. HYPOTHESIS: correcting that entry is enough.
- FACT: BD-048 has no independent witness. A missed prospective day cannot be recovered.

### 4.5 The dependency graph made M1 look longer than it is

DERIVATION: the wedge (BD-041) had 27 beads in its longest serial chain. With enough agents, the time to a milestone
cannot be shorter than its longest chain, so a wrong edge costs calendar time however many agents work. I read the reason
for every edge on that chain. Seven pointed at a parent when only one child was needed, and three waited for a receipt on a
help command that already works. Section 6.3 narrows them. Measured on the updated graph, the wedge chain is 20, M1 exit
goes from 32 to 25, and M0 exit from 22 to 18. No milestone loses a requirement.

`br ready` also hid work that can start now: the missing BD-006 and BD-008 code depends on nothing still open, but both
beads were blocked by their predecessors' receipts. BD-006.01 and BD-008.01 expose it. Before this check one open bead was
unblocked (BD-018.01); now ten are.

The opposite fault also existed. BD-035, BD-037.02 and BD-041 need the trip record `TripTrace`, and only BD-035.01 built it: a
capability child that no exit bead may wait for. The wedge would have arrived with that type missing. BD-035.03 now holds it.

## 5. If every open bead were done, would the gap close?

On paper, yes for the vision: every goal and every stage row has a bead. In practice no, because these gaps had none
before this check: the MSHA quoting rule, repeated-table workbooks, PDF extraction, storing accepted rows, the blocked
terms pages, an exact toolchain pin, a compile check of every target, observed exits in the e2e scripts, the JSON-table route,
and an early end-to-end run on a real slate. They have beads now. Two items still depend on people, not beads: the forecast witness and the Evidence
Lead's review of the partner package.

## 6. Bridge plan

### 6.1 What success looks like

- **First real number.** A captured PA workbook goes through production code to a typed claim: 103,947,203 source tons
  over 898 permits, with its support, licence tier and receipt.
- **First quarry run (BD-055.01).** `fquarry plant evaluate-slate` changes a crusher setting on a synthetic quarry; the
  product tons then go through reservation, ticket and invoice, and the balances reconcile.

The first real number opens a second one cheaply: MSHA's files are public domain, so the same path can publish a count of
active operations and hours by state. That is a claim about registered operations, never about tonnage.

### 6.2 Gap by gap

Size: S is under a day of agent work, M a few days, L a week or more (DESIGN estimates).

| Gap | Bead | Done when | Size | Serves |
|---|---|---|---|---|
| Rust version differs by worker | BD-001.03 | Every worker resolves 1.100.0 | S | all |
| `main` is red | BD-001.04 | Every target compiles; clippy, tests, `check-rider`, `bd-009.sh`, `bd-019.01.sh` pass at one commit | S | all; ANTI-5 |
| Candidate builds | BD-001.02 | Both targets build; smoke log | S | GOAL-5 |
| Missing contract types and bounds | BD-006.01 | 14 named types, `BoundStatuses`, alias exit 4, claim-audit ratio | M | GOAL-1, 2, 3 |
| Ledger evidence | BD-008.01 | 6/6 fixture table, 4 property tests, 11 script steps | M | GOAL-1, 8 |
| Checks that never meet the real thing | BD-068.02 | All e2e scripts run and record observed exits; the 7 M0 scripts that criteria name but nobody wrote are listed | M | ANTI-4, ANTI-5 |
| Plan facts without anchors | BD-014 | `--check-facts` passes on the real plan and runs in `bd-014.sh` | S | ANTI-5 |
| Blocked terms pages | BD-018.04 | Each of 17 sources captured or ruled out with a reason | S | GOAL-6; tape |
| MSHA quoting | BD-019.04 | 92,167 rows, 0 dropped | S | GOAL-3, 6 |
| PA workbook | BD-019.05 | 66 tables reconcile; Potter's omission reported | M | GOAL-6 |
| PDF tables | BD-019.06 | OK, USGS and TxDOT tables extracted within the margin rules of §6.5 | L | GOAL-6 |
| Rows dropped | BD-019.07 | `adopt` stores rows and yields a typed claim naming what it counts | M | GOAL-3, 6 |
| JSON-table route | BD-019.08 | README example passes; no covering test is ignored | S | GOAL-4, 6 |
| Pure spec checks | BD-027.03 | Mixture laws and `SpecCheck` usable without the pack loader | M | GOAL-1 |
| First slate | BD-028, 030.03 | GATE-PLANT-01 items 5 to 7 on the T0 path | L | GOAL-1 |
| Early end-to-end run | BD-055.01 | Slate to cash with one conserved balance | M | GOAL-1, 11 |
| Admissible set held up by measurement ranking | BD-032.01 | BD-031 can start without Tally | M | GOAL-1 |
| Trip record missing from the exit path | BD-035.03 | BD-035 builds against it without BD-035.01 | M | GOAL-1, 2 |
| Partner review | BD-056 | Dated Evidence Lead record; `bd-056.sh` exists | S | GOAL-7 |
| Forecast witness | BD-048 | One live prospective entry under a second principal | S, owner | Tape |

### 6.3 Order and edges

```text
BD-001.03 -> 001.04 -> 001.02 -> close 001, 003, 005, 004, 006, 008, 013 in order
BD-006.01, BD-008.01 ---------------------------^   (start now)

BD-019.04, 019.05, 019.08, 018.04 (start now) -> 019.07 -> FIRST REAL NUMBER -> 019.06 -> GATE-DATA-03

BD-028 + BD-027.03 -> 030.03 -> 055.01 FIRST QUARRY RUN
                          \-> 032.01 -> 031 -> 033.02 -\
BD-026 -> 036 (sealed world) -> 060 -> 037.01 ---------> 037.02 -> 037 -> 041 WEDGE
```

Edges changed. In each case the consumer keeps a path to the exact child it uses.

| Consumer | Was | Now | Why |
|---|---|---|---|
| BD-019.02, 012, 022 | BD-024.03 | removed; BD-019 and BD-068 keep it | They only run `robot-docs refusal`, which exits 0 today for every code they name. Their scripts still run it |
| BD-026 | BD-019 | BD-019.01, .02, .07 | Needs admitted bytes, tier and rider, not PDF or PA parsing |
| BD-021.07 | BD-019 | BD-019.02, .06, .07 | Needs TxDOT bytes and rows |
| BD-022, BD-056 | BD-019 | BD-019.02 and .03; BD-019.03 | Use the wall and the dialect registry |
| BD-036 | BD-030 | BD-030.03, BD-026 | Uses T0 slates and the random-number lift, not deposit or blast |
| BD-037.02 | BD-033 | BD-031, BD-033.02 | Uses the campaign plan and maintenance. BD-037 now waits on BD-033 directly, so no season closes before T0 is qualified |
| BD-031 | BD-032 | BD-032.01 | Uses the admissible set, not the ranking verb that waits on Tally |

Two edges I tested and kept. BD-003 stays on BD-001: moving it would save one step on paper, but closing that parent is
bookkeeping. BD-031 stays on BD-027.02: the plan needs real eligibility, and a parallel path through BD-027 is just as long, so
removing it would save nothing.

### 6.4 Making public tables prove their own parse

Many public tables print redundant totals. Use them as a checksum.

- **PA (FACT).** 65 of 66 county subtotals equal the sum of their rows. Potter's formula, `SUM(E976:E982)`, covers 7 of its
  8 permits: rows give 128,800, the subtotal prints 126,800. That omission is the whole 2,000-ton difference between
  103,947,203 and the printed statewide 103,945,203.
- **MSHA (DERIVATION).** With `|` as delimiter and fixed width W, a record with exactly W-1 delimiters has one possible
  split. All rows in the three files meet this, so bare quotes can be kept verbatim without guessing.

A mismatch is never repaired silently. It is recorded with its location, as Potter shows.

### 6.5 What the mathematics buys

Each item below replaces a sampled or eyeballed check with a proof, at the cost of a few lines.

1. **Which extraction errors can hide.** In a table with row and column totals, an error pattern is invisible only if it
   sums to zero along every row and column. The smallest such pattern has four cells, at the corners of a rectangle. So
   every error in one, two or three cells is detected, and a single error is located.
2. **Rounded tables.** If each figure is rounded to unit `u`, a line of `k` cells can miss its printed total by up to
   `(k+1)·u/2` without any error. The check must allow exactly that much and report it as the smallest error it can see.
   A stricter check rejects good tables; a looser one hides mistakes.
3. **Withheld cells are a trap.** With `k` withheld cells in a line, the printed total fixes their sum; with one, it fixes
   the cell. KILL-TWIN-1 forbids "reconstructable suppression". So a line with a withheld cell is reported as
   `SuppressedInMargin`, and the residual is never computed into a report, log or claim. My first version of BD-019.06
   missed this.
4. **Conservation for every feed, not a sample.** Where a T0 card is linear in the feed, exact column sums of 1 for dry
   solids, counting rejects, fines and pond, prove conservation for every feed in its regime box. That is one rational
   check per card, stronger than any number of random feeds. The random tests stay for the parts that are not linear.
5. **More agents do not shorten a chain.** Time to finish is at least the longest chain and at least total work divided by
   agents. Here the chain dominates, so narrowing an edge beats adding agents. That is why §6.3 exists.

HYPOTHESIS, for BD-045.01 only: once MSHA and permit records are linked, the overlap of two lists can bound how many
operations both miss. The usual estimate assumes the lists are independent, which these are not, so only bounds would be
honest. Nothing is planned on it before linkage exists.

### 6.6 Owner decisions

1. **Forecast witness (BD-048).** Who signs the Day-1 intake independently of the author, once a day or per entry? Daily
   signing would start BD-018.03.
2. **BLS access (BD-018.04).** Configure a contact User-Agent for BLS, as was done for SEC?
3. **PDF tool (BD-019.06).** Approve `pdftotext` as a pinned external program, or name another.
4. **Partner package (BD-056).** Who acts as Evidence Lead and signs the review? An agent may not.
5. **Workers.** Free space on `mac-mini-max`, and repair or exclude `vmi1153651`.

### 6.7 Stop rules

- If the corrected BLS entry still fails, record the lane as unavailable and move on. Do not try to evade a block.
- If a PDF table cannot be reconciled within its rounding allowance, quarantine it. Do not tune the extractor until it
  agrees.
- If BD-030.03 cannot start after BD-028 and BD-027.03, restore the old edge and say so. The same holds for every edge in
  §6.3.
- If BD-055.01 needs a new framework, stop and shrink it. It is one path through existing code.

### 6.8 Next reality check

Repeat when BD-019.07 closes, or in four weeks.

| Measure | 2026-12-22 |
|---|---|
| Beads closed on a receipt or an allowed smoke log | 1 |
| e2e scripts that pass on the current commit | 5 of 7 run; 49 not yet run |
| Targets in the main closure that fail to compile | 1 (`gate_geo_04_case.rs`) |
| Captured real files parsed end to end | 0 |
| Typed claims whose bytes came from the mirror | 0 |
| Live prospective forecasts under a witness | 0 |
| M1 product crates with a running verb | 0 of 5 |

### 6.9 Not doing

- No new crates beyond the plan's list, no new dashboards and no new audit framework.
- No rewrite of the M2 to M4 epics. They are split at each milestone, as the plan says.
- No features added to the bootstrap beads. BD-006 and BD-008 still get the code their own criteria already require.

## 7. Checks run at `d5a849b`

| Check | Result |
|---|---|
| Mac builds: cli, verify, ingest, sealer, xtask | Pass on `mac-mini-max` with 1.98.0; 1 dead-code warning (`fold.rs:380`) |
| All 40 M0 verbs, plus 4 inactive M1 rows | 40 have handlers; the 4 exit 2 with REF-492 as designed |
| `bd-012.sh`, `bd-013.sh`, `bd-014.sh`, `bd-048.sh`, `bd-067.sh` | Pass on the Mac, single OS user, `PassSelfVerified` |
| `cargo test -p fquarry-verify`, Rust 1.100.0, `ovh-a` | **Fail to compile** (§4.1); no test ran |
| `bd-009.sh`, `bd-019.01.sh` | **Fail** (§4.1) |
| Clippy, all targets, main closure, Rust 1.100.0, `vmi1152480` | **Fail**: 12 warnings that `-D warnings` turns into errors, and the example that does not compile (§4.1) |
| README JSON-table example | **Fail**, REF-301; the same document with an empty pointer passes |
| `plan_lint.py --milestone M0`; with `--check-facts` | Pass; **fail** with 15 paragraphs |
| Five M0 slices (`xtask slices`) | `all_passed: true`, `PassSelfVerified`, on `hz4` |
| Mirror history on the host | 1,976 of 1,976 receipts present and intact |
| Proposed MSHA quoting rule on all of `Mines.txt` | 0 cells break the rule; cells re-join to the same bytes |
| README unit example | 25 st wet at 4% gives exactly 21.77243376 t dry |
| README intake: reserve, retry, status, recover | Free 40, 35 and 4; retry and recovery append 0 frames |
| Second 60-ton reservation; changed payload | REF-304 and REF-306, exit 6, balances unchanged |
| Synthetic fulfilment | 2,500 cents on each side; a retry posts nothing |
| Real MSHA `Mines.zip`; PA-shaped workbook with two tables | Refused REF-261, both |
| MSHA mines with quotes neutralised, debug worker | 24,000 rows accepted, 0 dropped; full file REF-532 at 30 s |
| `corpus build --tier mvc-0 --real-only` | Refused REF-267, no staged inputs |
| Stable `rustfmt` on 361 `.rs` files | 83 differ |
| `cargo check --workspace --all-targets --keep-going`, main closure, 1.100.0, `vmi1152480` | **Fail**: exactly one target does not compile, `gate_geo_04_case.rs`, with 3 errors; 1 dead-code warning |
| Per-crate tests; the other 49 e2e scripts | **No result.** Queued on the shared workers. Last recorded test run: `1b12c8d` (2026-12-04), 1,153 passed and 1 flaky failure |

## 8. Corrections to earlier drafts

- The first draft said each mirror run destroys the previous receipts. Wrong: the save function archives each receipt.
- It said 37 M0 verbs have handlers. The number is 40.
- It told readers not to add anything to the bootstrap beads. BD-006 and BD-008 still lack code their criteria require.
- BD-068.02 told every M0 script to use the shared step logger. Seven bootstrap beads are required to use their own.
- It counted ten missing identity types for BD-006.01. The number is eight.
