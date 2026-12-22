# Reality check and bridge plan, 2026-12-22

Checked commit: `d5a849b` (main = master = origin). Labels follow AGENTS.md: FACT was observed in this check, DERIVATION
is computed from facts, DESIGN is a choice, HYPOTHESIS is untested. Consumer: the beads listed in §6. Retire this file
when those beads close. Where a bead and this file differ, follow the bead. Edit rounds are logged in `BEADS_R4.md`.

## 1. Verdict

The project has a strong evidence and ledger core. It does not yet have a simulator, a twin or a gym, and the current
commit is not green.

- FACT: none of the five M1 product crates exists (`materials`, `plant`, `tally`, `market`, `gym`). No production
  kernel for a slate, a stockpile, a haul or a dispatch choice was found.
- FACT: at least eleven checks and 16 unit or integration tests fail on `main` (§4.1). One target does not compile, so `cargo test` in the verifier crate runs no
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
| Five more e2e scripts, first run on 2026-12-22 | `bd-019.02`, `bd-019.03`, `bd-020`, `bd-024.03` and `bd-054` fail on `ovh-a` | `bd-054.sh` has a Python syntax error, so it never passed. In `bd-019.03` and `bd-020` the script and the code now disagree about an exit code. The completions file looks out of date. For `bd-019.02` the cause is only a hypothesis | BD-001.04 |
| 16 tests of the main closure | First full run since 2026-12-04: 1,281 pass, 20 fail, 5 ignored. 4 of the 20 fail because of the worker | The largest group: `forecast score` refuses `--witness-config`, because the verb registry never listed it. Also: `triage --cell` on an empty cell refuses its own answer. Full table on the bead | BD-001.04, 020 |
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

The Mac refused some builds because its system disk was nearly full, and one Linux worker (`vmi1153651`) refused this
repository while another project held its source folder. §6.6 records what was done about each.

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
  www.bls.gov notice registered as its `terms_url`. FACT: the refusal depends on the missing contact string, not on the page (§6.6).
- FACT: BD-048 has no independent witness yet. The design is decided (§6.5, Card A). A missed prospective day cannot be recovered.

### 4.5 The dependency graph made M1 look longer than it is

DERIVATION: the wedge (BD-041) had 27 beads in its longest serial chain. With enough agents, the time to a milestone
cannot be shorter than its longest chain, so a wrong edge costs calendar time however many agents work. I read the reason
for every edge on that chain. Seven pointed at a parent when only one child was needed, and three waited for a receipt on a
help command that already works. Section 6.3 narrows them. Measured on the updated graph, the wedge chain is 20, M1 exit
goes from 32 to 25, and M0 exit from 22 to 18. No milestone loses a requirement.

`br ready` also hid work that can start now: the missing BD-006 and BD-008 code depends on nothing still open, but both
beads were blocked by their predecessors' receipts. BD-006.01 and BD-008.01 expose it. Before this check one open bead was
unblocked (BD-018.01); now 14 are.

The opposite fault also existed. BD-035, BD-037.02 and BD-041 need the trip record `TripTrace`, and only BD-035.01 built it: a
capability child that no exit bead may wait for. The wedge would have arrived with that type missing. BD-035.03 now holds it.

## 5. If every open bead were done, would the gap close?

On paper, yes for the vision: every goal and every stage row has a bead. In practice no, because these gaps had none
before this check: the MSHA quoting rule, repeated-table workbooks, PDF extraction, storing accepted rows, the blocked
terms pages, an exact toolchain pin, a compile check of every target, observed exits in the e2e scripts, the JSON-table route,
and an early end-to-end run on a real slate. They have beads now. The two items that waited for people, the forecast witness and the review
of the partner package, were decided on 2026-12-22 (§6.6) and can go ahead.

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
| Partner review | BD-056 | Dated Evidence Lead record by an agent that did not write the package; `bd-056.sh` exists | S | GOAL-7 |
| Forecast witness | BD-048.01, then BD-048 | One live prospective entry whose time rests on an outside proof | M | Tape |
| Withheld cells and unmeasured flows | BD-019.09 | The planted 4 by 4 leak is found; ranges agree with full enumeration on random cases | S | KILL-TWIN-1, KILL-DATA-LIC |
| Scheduler coverage | BD-010.01 | Every schedule tried, or a stated bound with the count | S | GOAL-5 |
| Worlds that cannot be redrawn | BD-048.01, then BD-036, 060, 037.01 | A confirmation seed that depends on a block mined after the freeze | S | GOAL-2; ANTI-1 |
| No ceiling for gym scores | BD-037.03 | A planted double count is caught; no honest season exceeds the ceiling | M | GOAL-2; ANTI-1; KILL-WEDGE-DISC |
| Sampling error in lab results | BD-027.03, 036 | The guard band includes it, and gym assays are drawn with it | S | GOAL-1 |

### 6.3 Order and edges

```text
BD-001.03 -> 001.04 -> 001.02 -> close 001, 003, 005, 004, 006, 008, 013 in order
BD-006.01, BD-008.01 ---------------------------^   (start now)

BD-048.01 (start now) -> 048 -> 020 forecast tape;  048.01 -> 060 -> 037.01 (seeds after the freeze)
BD-019.09 (start now) -> 019.02, 029;               BD-010.01 (start now) -> 010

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

Rounds 4 and 5 started from failures found in this repository, not from interesting theory. Each method had to end in a small
piece of code, a check someone can rerun, and a plain way to fall back. Round 4 proposed six cards. Round 5 tried to break them. It
replaced the source of randomness in Card B, changed the test in Card C, and found two holes in Card A. Reading the finished beads in
refinement round 8 then showed that the check in Card D could never fire (§8).

The numerical checks are small simulations written for this review. They test the mathematics, not the product, and their worlds are toys.

| Failure found | Method | Card | EV | Bead |
|---|---|---|---|---|
| A forecast's time proof is signed but never compared with anything outside the project | Proof-of-work timestamps | A | 16 | BD-048.01 |
| One operator writes the policies and can also redraw the sealed worlds | Public randomness after the freeze | B | 24 | BD-036, 060, 037.01 |
| The rule for withheld table cells looks at one line at a time and misses leaks | Network flow | C | 20 | BD-019.09 |
| Nothing can tell a very good gym score from a scoring bug. BL-A7, the "sealed-truth bound", is one table row with no definition | Linear-programming duality | D | 10.7 | BD-037.03 |
| Lab results are treated as exact. The plan asks for sampling error and gives no formula | Sampling theory | E | 12 | BD-027.03, 036 |
| The scheduler test only requires more than one interleaving (`lab_harness.rs:998`) | Exhaustive search | F | 6.8 | BD-010.01 |

EV is (impact × confidence × reuse) / (effort × friction), each from 1 to 5. The scores are my judgement, and the entry bar is 2. Five
families of mathematics is the most this project should carry, so a further one must replace one of these.

#### Card A. A date nobody has to vouch for

- **Failure (FACT).** `verify_intake_witness` checks a real signature, but `proof_digest` is only signed over. No code compares it with a
  proof of time. A signer could state any time, and one owner controls the signing machine.
- **Idea.** Put the day's commitments in one manifest and anchor its hash in the Bitcoin chain through OpenTimestamps. Only a hash leaves
  the machine. The time then rests on proof of work, not on a person or a clock.
- **Upper bound (DERIVATION).** Use the median header time of the 11 blocks after the anchoring block. Block times can be wrong and even step
  backwards. That median is wrong only if at least 6 of those 11 miners stamp their blocks early.
- **Check (FACT, 2026-12-22).** 13 real headers from height 981103: hashes, links and work all verified with SHA-256 alone, in about 0.1 ms and
  1,040 bytes. One changed byte and one missing header were both caught. One of the 13 times did step backwards. The bound came 2 h 34 min
  after the anchor block's own time.
- **Hole 1, found in round 5.** A forecast has few likely values, so its bare hash can be guessed. Each manifest carries 256 random bits, revealed with
  the forecast.
- **Hole 2, found in round 5.** A timestamp proves that a manifest existed, not that it was the only one. Someone could anchor two opposite forecasts and
  reveal the better one. So manifests form one numbered chain in a public log file, and each states its number of entries. The claim
  "this was the only forecast" starts at the first public push that contains the entry.

| Field | Content |
|---|---|
| Change | BD-048.01: verifier module in `fquarry-wire`, daily manifest, `fqauditor` signing service, public log. BD-018.03 adds each day's mirror run to the same manifest |
| Graveyard | §11.17, append-only public logs. It names the same danger: showing different logs to different people |
| Baseline to beat | A signature by an account that the same owner controls |
| Budget | One stamp a day. Register at least 48 hours before a deadline: up to 24 hours pass before the next manifest, and anchoring takes hours more |
| Fallback | No complete proof before the deadline: the entry stays retrospective, as today |
| Main risk | The stamping servers disappear. Several are used at once, and a finished proof needs none of them |
| Rollback | Stop the service. Finished proofs stay valid |

#### Card B. Worlds that do not exist until the policy is frozen

- **Idea.** Freeze the policy, the analysis, the generator settings and a sealer secret, and anchor that commitment as in Card A. The seed of the
  confirmation panel is a hash of the secret and the header of the 12th block after the anchor. Nobody can know the worlds beforehand.
- **Why it matters here.** One operator owns every role. DERIVATION: a 5% test passes a worthless policy 51% of the time after 14 silent
  redraws, and 95% after 59.
- **What round 5 removed.** Round 4 used the NIST beacon, with drand as a spare. That meant a new mirror source, an outside service that calls itself a
  beta, and no proof that the pulse came after the freeze. A later block header is public, and the chain itself proves the order. BD-018.05
  was dropped before it was created.
- **What it does not stop.** Someone can run a confirmation, dislike it and stay silent. So every frozen request goes into the same public log and must end
  in a recorded outcome, and results are reported with the number of requests.

| Field | Content |
|---|---|
| Change | One seed rule in BD-036, the commitment in BD-060, and the order of steps in BD-037.01. Confirmation panels only |
| Baseline to beat | A commitment alone. It hides a seed but does not show how many were tried first |
| Budget | A wait of up to about a day and a half per confirmation request, because manifests are daily |
| Fallback | No anchor, no confirmation run. Development worlds never use this |
| Main risk | A miner throws away a block to change the seed. That costs a full block reward and gains nothing here |
| Rollback | Label the result as having no outside randomness |

#### Card C. What a table with withheld cells still gives away

- **Idea.** Draw each withheld cell as a link between its row and its column. The smallest and largest value a withheld cell can take, given
  the printed totals and the fact that no value is negative, are two maximum-flow problems. If the two are equal, the table reveals the cell.
- **Why the old rule fails.** "No line may have exactly one withheld cell" passes tables that leak. In a 4 by 4 table with nine cells withheld, every row
  and column has at least two, and cell (0,2) can still be computed.
- **Round 5 changed the test.** Round 4 only asked whether a cell can be computed exactly. Among 56 skewed random tables that pass the old rule, 2 gave a
  cell away exactly, but 27 fixed some cell within a 20% band. So the audit reports the width of the range, not only an exact hit.
- **The same code bounds unmeasured plant flows.** INV-TALLY-3 says a plant with too few meters must "emit bounds". With exact readings and known
  capacities, this gives the tightest possible bounds. It also shows, before any data exist, which meters can be checked against others.
- **Checks.** Exact recovery against linear algebra: 2,963 tables and 1,895 flow sheets, 0 disagreements. Ranges against full enumeration: 250 tables and
  300 flow sheets, 0 disagreements.
- **Earlier releases, added in refinement round 8.** Sums that are already public count too. The method still works if all sums split into two families in which any two
  either nest or do not overlap: 250 random tables with 800 extra sums, 0 disagreements. The history narrowed a range in 132 of them. Any other history is refused.
- **Hard limit.** It is valid for two-way tables only. In three-way tables, checking slice by slice called a cell safe 1,171 times, and the whole table
  still fixed it in 604. Three-way tables are refused.

| Field | Content |
|---|---|
| Change | BD-019.09: one pure library. Used by BD-019.02 (REF-252) and BD-029. BD-019.06 does not wait: it publishes printed cells only |
| Graveyard | §10.2, max-flow. The ordinary algorithm is enough at this size |
| Baseline to beat | The one-line rule in BD-019.06, which I wrote |
| Budget | Up to a registered table size. Above it, refuse |
| Fallback | If the audit cannot run, publish no derived figure from that table |
| Main risk | Someone uses it to compute a withheld value. For a source's withheld cells it returns positions and a verdict, never the range |
| Rollback | The one-line rule stays in place underneath |

#### Card D. A ceiling no honest policy can beat

- **Idea.** Relax a season to a linear program: maximise `c·x` subject to `A x ≤ b` and `0 ≤ x ≤ u`, with full knowledge of the world. For **any** prices
  `y ≥ 0`, `U(y) = b·y + Σ_j u_j · max(0, c_j − (Aᵀy)_j)` is at least the best possible score.
- **Why it is safe.** The bound holds for any `y ≥ 0`, so the solver that proposed `y` needs no trust. One exact evaluation is the whole check. Poor
  prices give a loose ceiling, never a false one.
- **What it does.** A score above the ceiling proves a scoring bug or an exploit. If the ceiling is barely above the baseline, no policy can show an
  advantage in that world. So a weak season design can be rejected on development worlds. That costs no confirmation budget and does not use the one
  redesign that KILL-WEDGE-DISC permits.
- **Check.** 600 toy load-out worlds: 0 honest scores above the ceiling. A planted bug that counts one load twice was caught in 171.
- **Second test, added in refinement round 8.** Also ask whether the score is more than the recorded plays are worth. In a new run of 600 toy worlds this caught the
  double count in all 600, and the ceiling alone in 247. The ceiling is still needed: it uses only the world and the score, so a wrong play log cannot hide from it.
- **Limits, from round 5.** The ceiling assumes perfect foresight, so "40% of the ceiling" does not mean 60% was left on the table. It is never published that way.
  A high ceiling does not prove that two policies can be told apart; only a low one proves something. On held worlds the sealer releases only pass or fail,
  because the number itself describes the world.

| Field | Content |
|---|---|
| Change | BD-037.03: exact ceiling library in `fquarry-gym`. BL-A7 in BD-037.02 uses it |
| Graveyard | No entry fits. The method is convex duality, with §0.11 for how much assurance to claim |
| Baseline to beat | Compare with BL-A2 and trust the scorer |
| Proof obligation | Every season the engine accepts maps to an `x` with `A x ≤ b`, and its score is at most `c·x`. Checked on every run |
| Budget | A fixed iteration cap for finding `y`. When it runs out, use the best `y` so far. `y = 0` is always valid |
| Fallback | A play that breaks a row but stays within the ceiling: report BL-A7 as absent, file a defect, keep the season result. A score that is above the ceiling or not explained by the plays stops the gate |
| Main risk | A constraint that is too tight makes the ceiling false. The check of the plays names that row; dropping a constraint is always safe |
| Rollback | Remove the BL-A7 row from the slate. Nothing else reads it |

#### Card E. Lab results that carry their own sampling error

- **Idea.** For a sieve result, `Var = p(1−p)·[(1−p)·m_c + p·m_f] / M`: `p` is the true oversize fraction, `m_c` and `m_f` are the average piece masses
  above and below the sieve, and `M` is the sample mass.
- **In numbers.** With a 10 kg sample of roughly 28 mm and 14 mm stone [U] and a 5% limit, a lot at a true 4% reads as failing about 1 time in 6. A lot at
  a true 6% reads as passing more than 1 time in 5. The formula matched simulation (0.0106 both ways).
- **Round 5: the gym needs this more than the product does.** If gym assays are exact, a policy learns to run at 4.9% with no risk. With a real sample that lot is
  rejected 47% of the time. To keep the risk under 5%, the true value has to stay below about 3.4%. So BD-036 draws each assay with this error.
- **Limit.** It assumes a well-mixed lot. Segregation adds error, so this is a lower bound and is labelled as one.

#### Card F. Try every schedule of the small program

- **Idea.** The pinned `asupersync 0.7.0` already contains an exact schedule explorer. The intake test has about four tasks, which may be small enough to try
  every order instead of 1,000 random ones.
- **Limit.** It covers one worker and no injected faults. If the search does not finish within its limits, the result is "bounded", with the number tried. That
  also closes the bead. Give it a day, not a week.

#### How the cards fit together

| Pair | Rule |
|---|---|
| A and B | One verifier module and one public log serve both. A is built first |
| D and E | The ceiling must use the assay results drawn in the world, not the true quality. Otherwise a load that passes by luck beats the "ceiling" |
| C and Tally | The library gives bounds from exact readings. BD-029 handles noisy readings and does not claim these bounds for them |
| D and BD-031 | BD-031's solver proposes the prices. The ceiling check never trusts it |

Order: A, C and F can start today. B follows A. E comes with BD-027.03. D waits for the first world.

#### Exact identities added to existing beads

- **BD-028.** If every type of ledger event moves mass without creating any, then every sequence of events conserves mass. One check per event type
  replaces sampling over sequences.
- **BD-035.03.** Over any finished trace, the time integral of trucks on site equals the sum of their times on site, exactly. A trip log that breaks this
  has lost or double-counted a truck.

#### Kept from earlier rounds

1. **Which extraction errors can hide.** In a table with row and column totals, an error pattern is invisible only if it sums to zero along every row and
   column. The smallest has four cells, at the corners of a rectangle. So every error in one, two or three cells is detected, and a single error is located.
2. **Rounded tables.** If each figure is rounded to unit `u`, a line of `k` cells can miss its printed total by up to `(k+1)·u/2` without any error. The check
   allows exactly that much and reports it as the smallest error it can see.
3. **Conservation for every feed.** Where a T0 card is linear in the feed, exact column sums of 1 for dry solids, counting rejects, fines and pond, prove
   conservation for every feed in its regime box. The random tests stay for the parts that are not linear.
4. **More agents do not shorten a chain.** Time to finish is at least the longest chain and at least total work divided by agents. Here the chain dominates, so
   narrowing an edge beats adding agents. That is why §6.3 exists.

#### Considered and rejected

| Idea | Why not |
|---|---|
| Ceiling as a statistical adjustment to save test blocks | My first run promised 68% fewer blocks. For three realistic policies the saving was 3% to 31% |
| NIST or drand beacon | Replaced by block headers (Card B) |
| Timestamps from a certificate authority (RFC 3161) | Faster, but someone has to be trusted, and checking them needs new certificate code |
| Estimating missing operations from two overlapping lists | Needs MSHA and permit records linked first, and the lists are not independent. Bounds only, for BD-045.01 |
| Fault injection guided by lineage (§13.13) | Useful after Card F shows what the plain search covers |
| New exact LP certificates, minimax regret, always-valid tests, shared random draws | Already in the plan (G-PLANT-2, GATE-GYM-06, §11.4, §13.4) |
| Zero-knowledge proofs of a season | Large effort. The independent verifier already reruns the season |

### 6.6 Decisions of 2026-12-22

The owner delegated these five questions and named two answers: agents may act as Evidence Lead, and the BLS contact string is approved.

1. **Forecast witness (BD-048, BD-048.01).** One manifest per day, signed by the `fqauditor` account on `vmi1152480` and anchored through
   OpenTimestamps (§6.5, Card A). The signature says which service accepted the entry. The outside proof says when. Neither is enough alone.
2. **BLS access (BD-018.04).** Approved. FACT, tested from the mirror host: with `fquarry-mirror/0.1` the BLS terms page returns 403. With
   `fquarry-mirror/0.1 (+https://franken-aggregates.com)` the same page returns 200, and so does the WPU1321 series, up to November 2026.
   The string holds no name and no email address. The binary has to support it first, because the config file rejects unknown keys.
3. **PDF tool (BD-019.06).** `pdftotext` is approved, as a separate process with a pinned version and digest, and a licence row.
4. **Partner package (BD-056).** An agent may act as Evidence Lead. It must not be the agent that wrote the package, and the record says that
   an agent did the review.
5. **Workers.** `vmi1153651` stays in the pool: it was busy, not broken. On `mac-mini-max` an idle 44 GB build cache was moved to the build disk, with links
   left in its place. Nothing was deleted.

### 6.7 Stop rules

- If BLS later refuses the honest contact string, record the lane as unavailable and move on. Do not try to evade a block.
- If a PDF table cannot be reconciled within its rounding allowance, quarantine it. Do not tune the extractor until it
  agrees.
- If BD-030.03 cannot start after BD-028 and BD-027.03, restore the old edge and say so. The same holds for every edge in
  §6.3.
- If BD-055.01 needs a new framework, stop and shrink it. It is one path through existing code.
- If a card in §6.5 fails its own check, use its fallback and say so. No milestone waits for a card to be clever.

### 6.8 Next reality check

Repeat when BD-019.07 closes, or in four weeks.

| Measure | 2026-12-22 |
|---|---|
| Beads closed on a receipt or an allowed smoke log | 1 |
| e2e scripts that pass on the current code | 33 of 56; 9 fail, 14 have no usable result |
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
| Mathematics of §6.5, throwaway scripts | Each result is stated in its card. They test the method on toy data, not the product |
| 13 real block headers from height 981103 | Links, hashes and work verify; a changed byte and a missing header are caught |
| BLS pages from the mirror host, two contact strings | 403 with today's string, 200 with the approved one (§6.6) |
| Longest chains after the four new beads | Unchanged: M0 exit 18, wedge 20, M1 exit 25; 0 cycles |
| `partner_package_bd056.rs` after its edit on 2026-12-22 | Pass, 4 tests, `ts1`. The rules for a finished review were also replayed on five filled-in copies |
| 41 e2e scripts, `ovh-a`, 1.100.0, one OS user | 30 pass (`PassSelfVerified`), 9 **fail** (§4.1, and `bd-024.02`, whose last step is not built yet). `bd-003` and `bd-017` call `rch` themselves, so running them inside a worker proves nothing |
| `cargo test`, main closure without examples, `ts1`, 1.100.0 | **Fail**: 1,281 passed, 20 failed, 5 ignored; 4 of the 20 are the worker's doing |
| `cargo test`, ingest closure, `ts1`, 1.100.0 | Pass: 121 passed, 0 failed, 0 ignored (`PassSelfVerified`) |
| Oracle tests; the other 12 e2e scripts | **No result** when this was written. Last recorded test run: `1b12c8d` (2026-12-04), 1,153 passed and 1 flaky failure |

## 8. Corrections to earlier drafts

- The first draft said each mirror run destroys the previous receipts. Wrong: the save function archives each receipt.
- It said 37 M0 verbs have handlers. The number is 40.
- It told readers not to add anything to the bootstrap beads. BD-006 and BD-008 still lack code their criteria require.
- BD-068.02 told every M0 script to use the shared step logger. Seven bootstrap beads are required to use their own.
- It counted ten missing identity types for BD-006.01. The number is eight.
- My rule for withheld cells in BD-019.06, "no line with exactly one", misses real leaks. Card C replaces it.
- I first claimed that the ceiling saves 68% of the test blocks. For realistic policies it is 3% to 31%, so the idea was dropped.
- BD-018.04 called the BLS block a terms-page problem. The cause is the contact string.
- I called `vmi1153651` broken. It was busy with another project's build, and a source lock made my jobs fail there.
- BD-037.03's check could never report a score above the ceiling, because an earlier test caught the same case and filed it as harmless.
  A double count would have passed. The two tests now give separate verdicts, and an overpaid or impossible score stops the gate.
- BD-048.01 told authors to register 24 hours before a deadline. With one manifest a day that can be too late. It is 48 hours.
- BD-036 and BD-037.02 still quoted the old §32.5 rule, which draws the worlds before the freeze. Both are corrected.
