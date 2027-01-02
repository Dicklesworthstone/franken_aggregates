# FrankenAggregates

A bottom-up simulation system and gym for AI agents that manage U.S. construction aggregates assets and companies
end to end. It also includes a national and metro digital twin built from free public data. FrankenAggregates is
built on [asupersync](https://github.com/Dicklesworthstone/asupersync) and the franken suite, and it extends
FrankenSim and its materials database.

> **Status: M0 is built, and 37 of its 40 exit stages have an independent `Pass`, 36 of them at commit `e44ef91`.**
> The [status note](#repository-layout) below the repository layout names the other three and what they wait for.
> The repository includes exact quantity and money primitives, temporal and claim semantics, a durable journal
> and reservation machinery, public-data capture tooling, and an initial `fquarry` read surface.
> The CLI exposes synthetic local calculations, bounded reads and owner-provisioned Sim intake with durable
> retry/status recovery. The complete simulator and gym start with M1 and are not here yet.

## Try the candidate CLI

These commands show the state of the build and the next step, the five public forecast lanes and the local input
contracts. Inside this project's own setup Cargo runs through RCH, as [AGENTS.md](AGENTS.md) requires. Anywhere else,
run only the `cargo run …` part; `rustup` installs the pinned toolchain on first use.

~~~bash
rch exec -- env CARGO_TARGET_DIR="${RCH_TARGET_BASE:-${TMPDIR:-/tmp}}/rch_target_fquarry" \
  cargo run -p fquarry-cli -- triage --json

rch exec -- env CARGO_TARGET_DIR="${RCH_TARGET_BASE:-${TMPDIR:-/tmp}}/rch_target_fquarry" \
  cargo run -p fquarry-cli -- forecast lanes --show-power --json

rch exec -- env CARGO_TARGET_DIR="${RCH_TARGET_BASE:-${TMPDIR:-/tmp}}/rch_target_fquarry" \
  cargo run -p fquarry-cli -- robot-docs schemas --json
~~~

With the built `fquarry` binary on `PATH`, its published synthetic unit fixture can be used directly:

~~~bash
fquarry robot-docs schemas --json |
  python3 -c 'import json,sys; json.dump(json.load(sys.stdin)["data"]["unit_example"], sys.stdout)' |
  fquarry unit explain --input - --show-card --json
~~~

The example starts with 25 short tons as weighed and 4% water by wet mass. The expected arithmetic is
24 dry short tons plus 1 short ton of water; the dry quantity is exactly 21.77243376 metric tonnes.
This evaluates an explicitly supplied synthetic conversion without creating stock or cash.

Other candidate reads include `time cut`, `claim show|explain|trace|absence`, and
`ledger show|trace|verify|replay`. Use `fquarry robot-docs verb <command path>` or a route's `--help`
for its arguments. JSON inputs are bounded local files or standard input; reference-only resolution
and other unfinished integrations return an explicit unavailable result.

The [CLI contract](crates/fquarry-cli/CONTRACT.md) documents the exact input families, required ledger
head selection, synthetic-input restrictions, degradation, and the limits of prefix verification.


### Export and check an immutable journal

Add an `export` binding to the documented ledger query to return the selected journal's original
frame and payload bytes. It binds build, interpretation, determinism class, target and synthetic
scope; supplied metadata still needs an independent expectation. Export does not modify the cell.

~~~bash
fquarry ledger replay --input journal-query.json --json > replay-response.json

python3 -c 'import json,sys; json.dump(json.load(sys.stdin)["data"]["replay_bundle"], sys.stdout, sort_keys=True, separators=(",",":"), ensure_ascii=False)' \
  < replay-response.json > replay.json

fquarry-verify journal --trust trust-root.json --expect expected.json \
  --expect-digest "$EXPECTED_DIGEST" --checkpoint checkpoint.json --json replay.json
~~~

Provision the expectation and its BLAKE3 digest outside the reporter's write scope; the producer
does not generate the expected complete roster. A valid signed checkpoint permits
`VerifiedWithinScope`; omitting it permits only `LocalHistorical` with unwitnessed chronology.
The verifier checks bytes, identities and coverage against supplied roots. Add an independently
pinned resource configuration to reconstruct the reservation arithmetic as well:

~~~bash
fquarry-verify journal --trust verifier-root.json --expect expected.json \
  --expect-digest "$EXPECTED_DIGEST" --checkpoint checkpoint.json \
  --resources resources.json --resources-digest "$CONFIGURATION_DIGEST" --json replay.json
~~~

`resources.json` is the canonical `fquarry.reservation-config.v1` object (cell, complete world,
cut, scope and resource definitions). `CONFIGURATION_DIGEST` is its domain-separated configuration
digest, provisioned outside the reporter's write scope. A successful `ledger replay` export with a
reservation configuration includes `data.resource_configuration` and
`data.resource_configuration_digest`; save the object using RFC 8785 canonical JSON, with no trailing
newline. The independent checker reconstructs
physical, reserved and free quantities from original reservations, current fulfilment tickets,
linked corrections and releases. Aliases and recorded refusals do not debit resources. The result
checks resource arithmetic; current authority, holds and the measurement of openings remain outside
that claim. For authorized-reservation journals, also check the recorded grant structure and
shared ancestor exposure:

~~~bash
fquarry-verify journal --trust verifier-root.json --expect expected.json \
  --expect-digest "$EXPECTED_DIGEST" --checkpoint checkpoint.json \
  --resources resources.json --resources-digest "$CONFIGURATION_DIGEST" \
  --authority-history --json replay.json
~~~

This mode checks recorded charter/mandate lineage, attenuation, effective scope and time, actor
bindings, and cumulative resource exposure for every ancestor. For example, two sibling reservations
of 60 and 30 can fit physical stock of 100 while exceeding a shared charter ceiling of 80. Fulfilment
and corrections do not recharge that exposure; explicit releases credit the original lineage, and
retry aliases leave it unchanged. Plain reservation journals lack the required grant records.

The `data.authority` report is scoped to `RecordedGrantStructureAndExposure`. Its ceilings are those
last applied in successful recorded transitions; it does not authenticate grant issuance, current
authority, revocation/hold history or source reads. The existing resource report retains its own
arithmetic-only scope.

A journal of forecasts is checked against what was really published. Give the frozen panel, the
archive of releases and the scorecard that you were shown:

~~~bash
fquarry-verify journal --trust verifier-root.json --expect expected.json \
  --expect-digest "$EXPECTED_DIGEST" --checkpoint checkpoint.json \
  --panel panel.json --panel-digest "$PANEL_DIGEST" \
  --releases releases.json --releases-digest "$RELEASES_DIGEST" \
  --scorecard scorecard.json --json replay.json
~~~

The verifier recomputes every score from the first published value. It refuses a score taken from a
later revision, a forecast that arrived after the deadline or after publication, and a scorecard that
leaves a forecast out; `refusal.evidence` names which one happened. For example, a 90 % forecast that an
index passes 100 loses 0.56 Brier points to a 50 % comparator when the first print is 98, even if a
revision later lifts the index to 102.

None of these modes issues a milestone gate `Pass`. See the
[verifier contract](crates/fquarry-verify/CONTRACT.md) for the trust and replay boundaries.

### Run a synthetic resource reservation

The registered intake route uses a real native runtime task and durable company cell. First save the
`synthetic_intake.scenario_example` from `fquarry robot-docs schemas --json` as `scenario.json`.
Initialize a **new** absolute path and save the returned `data.next_request` as `request.json`:

~~~bash
fquarry intake --cell /absolute/path/to/new-cell --initialize scenario.json --json
fquarry intake --cell /absolute/path/to/new-cell --input request.json --json
fquarry action status --cell /absolute/path/to/new-cell --occurrence reserve-1 --json
~~~

The published scenario opens with 100 dry short tons, 80 loading minutes and 12 cubic metres of headroom.
Its example request reserves 60, 45 and 8 respectively, leaving 40, 35 and 4 free. Repeating the same
request returns its stored disposition without a second debit. Setup pins the resource and authority
limits separately from requests. These are explicitly synthetic premises at the scenario's fixed
evaluation instant; independent runtime qualification remains pending.

If publication is interrupted, retain the original occurrence and explicitly resolve it:

~~~bash
fquarry intake --cell /absolute/path/to/new-cell --recover --occurrence reserve-1 --json
~~~

Recovery checks current owner access under the exclusive cell lock and resolves the selected
old or candidate head. It returns the stored receipt or proved absence, appends no frame and
admits no new effect. Repeating it is safe; `action status` remains read-only.

Submit and recovery accept `--timeout-ms 0..30000` (default 30000). This is a cooperative host
deadline checked before publication or recovery barriers; it does not advance the modeled clock
or interrupt blocked operating-system I/O. A deadline on a recorded retry still returns its
original receipt. An interrupted publication remains exit 9 until recovery resolves it.

Submit, status and recovery also return `data.effect_state` when that effect has an admitted
reservation. It includes the original reservation transition, remaining and released resource
amounts, and each fulfilment ticket's current revision and quantities. This projection belongs
to `data.head`; an older occurrence's receipt retains its original disposition.

### Economic results for synthetic fulfilments

An owner-provisioned scenario can now bind an explicit book coordinate, complete monetary
basis and classified policy premise. Fulfilments and corrections carry economic drafts in
the same durable journal record as their resource effects. Exact retries and occurrence
aliases reuse the original economic effect; a correction replaces the current ticket's
recognized amounts through linked supersession.

`fquarry robot-docs schemas --json` supplies complete
`data.synthetic_intake.economic_scenario_example` and
`data.synthetic_intake.economic_fulfilment_example` inputs. Initialize the economic
scenario, submit the returned reservation `next_request`, and bind the fulfilment template
to the setup response's `data.scenario.scenario_digest`. The example explicitly supplies
a $25 recognition for its physical fulfilment; no price is inferred from tonnage.

Responses include `economic_projection` with exact gross debits and credits, net cents,
full money basis, active and superseded event counts, and source/fold digests. Status and
overview show the current committed cut; receipt-selected historical ledger reads retain
the earlier physical and economic state. Arithmetic or fold-budget failures are checked
before publication. Every result remains **synthetic and NotBookedInFA**, with accounting
classification and independent qualification still pending. Resource-only scenarios keep
`economic_projection: null`.

### Quarantine an explicitly selected JSON table

Native JSON is decoded by the separately built ingest worker. Supply a local file and an exact
table selection; `--json-table` requires `--worker-bin` and cannot be combined with
`--workbook-table`. This example uses **synthetic data and an illustrative mapping**, not an
assertion about an SEC publisher's JSON schema:

~~~bash
cat > synthetic-records.json <<'JSON'
{"records":[{"record_id":"synthetic-1","quantity":25}]}
JSON

cat > json-table.json <<'JSON'
{
  "pointer": "/records",
  "shape": "record_array",
  "columns": [
    {"field": "record_id", "output_header": "ID"},
    {"field": "quantity", "output_header": "SOURCE_TONS"}
  ]
}
JSON

fquarry data quarantine --file synthetic-records.json \
  --json-table json-table.json --worker-bin /absolute/path/to/fquarry-ingest \
  --source sec.edgar --dialect sec_edgar_json_v1 --emit-report --check-pii --json
~~~

The expected selected row count is 1 and `accepted_tons_sum` is the exact string `"25"`.
`unit_native` is `"st"` from the registered dialect. The command does not infer the input's
units or perform a conversion; the example explicitly supplies that interpretation.

The `pointer` uses RFC 6901 JSON Pointer syntax; an empty pointer selects the document root.
`record_array` selects an array of objects. `arcgis_feature_set` selects an ArcGIS response
object and reads its `features[].attributes`; use this shape for native JSON under a registered
`arcgis_json_or_csv` dialect. Every selected record must contain exactly the mapped native
fields. Missing or unmapped fields and nested cell values refuse, so columns cannot disappear
silently. Field names are exact, including case, and no schema is inferred.

JSON `null` becomes a typed `NotObservable` absence, distinct from an empty string, numeric zero
and an agency suppression token. Integral decimal and exponent numbers are converted exactly
within `i128`; nonintegral numbers retain their original lexical text. A nonintegral value in
the selected tons column refuses instead of entering an integer total. Duplicate object keys,
out-of-range integers and bounded-input violations also refuse. Native PII fields cannot be
renamed around their registered drop policy, and residual checks retain original numeric
spellings. Declared ArcGIS errors or truncated responses refuse; the worker does not fetch the
next page.

The response binds the document digest, selection, selected row and column counts, and explicit
null count to the worker result. Counts cover the selected response only. Parsing grants no
source authenticity, complete dataset coverage, unit conversion, corpus admission or independent
gate receipt. The [CLI contract](crates/fquarry-cli/CONTRACT.md) gives the exact selection and
refusal boundaries.

### Quarantine a table on the pages of a PDF

Many state and federal figures are only published as a table in a PDF. `--pdf-table FILE` reads one such table
and checks it against the totals that the page prints:

~~~bash
fquarry data quarantine --file mis-2026q2-conagg.pdf \
  --pdf-table ingest/crates/fquarry-ingest/tests/fixtures/usgs_mis_2026q2_table_2.json \
  --worker-bin /absolute/path/to/fquarry-ingest \
  --source usgs.mis_conagg --dialect usgs_mis_pdf_v1 --emit-report --check-pii --json
~~~

The file given with `--pdf-table` describes the table: its pages, the lines above and below it, its columns and its
totals. A word that fits no column or row refuses the table, so nothing is lost unseen. If one figure is wrong,
its row and its column no longer add up; the command then exits 8 and names that cell in
`data.pdf_table_margins.suspect`. Differences that rounding can explain are allowed and shown. A figure that the
publisher withholds (`W`) stays withheld: no output gives the difference that would reveal it.

This needs the version of Poppler's `pdftotext` that `registries/dialects.toml` pins by SHA-256. Another version
is refused before it reads a page.

### Check the forecasts we made in advance

Fourteen forecasts were committed in December 2026, before the figures they are about exist: U.S. and Texas tonnage
of crushed stone and of sand and gravel (USGS), the producer price index for construction aggregates (BLS), Vulcan
Materials' shipments, and the hours that operators' employees work at U.S. crushed-stone mines (MSHA). Each one is a
full distribution beside a simple rule, such as "same as last year". Our witness service, under its own account,
signed each commitment, and a Bitcoin timestamp proves the latest time by which it existed. The files are in
`registries/day1_tape`.

The audit writes its journal into the folder it reads, so work on a copy:

~~~bash
cp -R registries/day1_tape day1-check
fquarry forecast due --tape-dir day1-check --json
fquarry forecast audit --tape-dir day1-check --witness-config registries/witness_trust.json --show-vintages --json
fquarry forecast show --tape-dir day1-check --opportunity rl-agg-02.stone.us.2026q4 --json
~~~

`due` lists the fourteen questions. `audit` recomputes every fingerprint, signature and timestamp offline, and
refuses the whole tape if one byte of a forecast has changed. `show` then prints one forecast. The one above says
379 million metric tons of U.S. crushed stone for the fourth quarter of 2026, with an 80 % range from 370 to 399
million; the simple rule says 375 million.

No outcome is published yet, so every forecast is still open and nothing here says how good they are. Once a figure
is out, `fquarry forecast resolve` scores the forecast and its simple rule against the first published value, and
`fquarry forecast score` adds the results up. `resolve` asks for our witness's signed proof that the value is the
first one published. The tool that makes this proof handles the four price-index forecasts, the first of them due in
January 2027, and the eight about USGS tons. It does not yet handle Vulcan's shipments and the MSHA hours.

## Why aggregates

Crushed stone and construction sand and gravel are the largest mined commodities in the U.S. by tonnage. They are
heavy and cheap per ton, so haul cost bounds each quarry's market. That makes the business a network problem: what
lies in the deposit, what the plant can make from it, what sits in each stockpile, which jobs a truck, rail car or
barge can reach in time, and what the permits allow. The industry is asset-heavy and runs on operational data.
Much of that data is public: MSHA mine records, USGS minerals statistics, state production and permit files, DOT
source catalogues and bid tabulations, and SEC mining-property disclosures.

FrankenAggregates models that whole chain from the bottom up. Agents can operate it, and the evidence behind every
number it produces can be checked. The design follows the pattern of
[franken_mining](https://github.com/Dicklesworthstone/franken_mining), another natural-resources system in the
same suite.

## What it will be

| Component | What it does | Plan home |
|---|---|---|
| Bottom-up simulator | deposit → blast → co-product slates → stockpiles → quality → haul → market → books | Part III |
| National and metro twin | one public evidence spine; a national roll-up and metro views (Dallas–Fort Worth first) | Part IV |
| Gym | sealed worlds, frozen policies, paired confirmation, planted exploits, a forecast tape | §32 |
| Agent-operable layer | one envelope over four worlds, mandates and admission, a robot-first CLI | §§33–34 |
| Operator learning | tenant-private calibration, operator-run studies, evidence procurement | §§24, 27 |
| Joint design and capital | slates, plant topology, schedule, logistics and capital on one cash ledger | §§16, 26 |
| Decision cockpit | human views over the same query layer the agent uses | §34 |
| Substrate | asupersync and the franken suite, FrankenSim lifted, franken_accounting out of process | Part VI |

The simulator conserves dry mass and water on six clocks: event, hour, day, week, quarter and year. The gym runs
five kinds of season: dispatch, campaign, commercial, reserve and franchise. There are four worlds:

- **Sim** is the only world that commits modelled business effects, and only under a mandate.
- **Replay** reconstructs an immutable recorded cut, read-only.
- **Shadow** serves an approved tenant's read-only observations and private drafts.
- **Reality** serves licensed public analysis and scoped forecast registration.

A score, signature or world change never grants side-effect authority.

### What it is not

- **Not a controller.** No build has an actuator to a real plant, scale, fleet, dispatch, quoting, banking, filing or
  securities system. People carry out every treatment.
- **No advice.** It gives no legal, tax, engineering, appraisal or investment advice.
- **No competitor intelligence.** No non-public competitor data enters any store.
- **No sign-offs.** It does not disclose reserves or resources, and it does not provide qualified-person or
  geotechnical sign-off.
- **Not a complete national map.** Coverage is claimed per support, with its denominator.
- **Not a general ledger.** franken_accounting is the book of record, reached only as a subprocess.
- **Out of scope:** Canadian operations, industrial and frac sand, dimension stone, cement and lime. Canadian
  public data is used only as a data lane and for cross-border supply.

## Free public data

The twin is built from free government and regulator data, and each source is pinned by content hash with its
licence tier. The first week's priority set (plan §38.8):

| Source group | What it supplies |
|---|---|
| MSHA (`msha.core`) | the mines file, controller and operator history, quarterly and yearly hours and production |
| USGS (`usgs.mis_ts`) | Mineral Industry Surveys, the aggregates time series since 1971, Mineral Commodity Summaries |
| Pennsylvania DEP, Virginia DMM, Oklahoma DOM | state production and permit files that independently check the national figures |
| TxDOT rated source quality catalogues | which sources a DOT approves, for which uses |
| WSDOT, ODOT (Oregon), TxDOT bid tabulations | installed-bid prices under their own measurand |
| BLS and EIA | producer price indexes, wages, employment, diesel and power prices |
| SEC EDGAR | 10-K and 10-Q filings, Exhibit 95 MSHA mine lists and S-K 1300 reserve tables for listed producers |
| DOJ, FTC and NAAG | aggregates merger cases and their market definitions |
| NTAD, USACE, FAF | rail and truck networks, docks and waterways, freight flows |

Later corpora add Census, STB, EPA, USGS 3DEP lidar, NLCD, state parcel layers and Canadian provincial feeds
(plan §38.8, Appendix E.3–E.4). Paywalled series are left out. Each one is replaced by a named free proxy, with an
explicit ceiling on what the proxy can support.

## Built on

- **asupersync and the franken suite** for the runtime, storage, the MCP surface and verification (plan Part VI,
  §35).
- **FrankenSim and its materials database (matdb).** FrankenAggregates lifts what it needs with content hashes and
  adds the first aggregate test-property packs: TxDOT first, then WSDOT, SCDOT and Iowa DOT (plan §37).
- **franken_accounting** is the book of record. It is reached through `fa --json` and a signed intent outbox (plan
  §39).
- **franken_mining** is the worked example of the simulation-and-gym pattern (plan §7).

The crate prefix is `fquarry-`, the CLI is `fquarry` and refusal codes are `FQUARRY-REF-nnn`.

## Milestones

| Milestone | Month | Theme |
|---|---|---|
| M0 | 3 | a core that refuses correctly, and clocks that have started |
| M1 | 6 | the wedge: one signed six-link trace (Tally → slate LP → load reservation → dispatch → receipt → independent verify) |
| M2 | 12 | breadth with bounds: logistics, the twin, field import, DecisionCards, MCP |
| M3 | 18 | water, space and the first shadow |
| M4 | 24 | the company: capital and M&A DecisionCards, the accounting bridge |

Every milestone exits only when its staged gates pass and each one has its own receipt (plan §45).

## Repository layout

```
COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md   the plan (assembled; do not hand-edit)
AGENTS.md                                      rules for every agent working here
MOR_CASE.md                                    neutral evidence case file (E### rows, verification ledger)
MOR_CLAIMS.jsonl                               audited claims from the modes-of-reasoning run
MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md
deep_research_prompt*.md, deep-research-results-chatgpt*.md   owner documents (unverified; errors recorded)
franken-stack.lock                             admitted StackUseRecord entries across closures
.beads/issues.jsonl                            the bead graph (br workspace, prefix fq)
.mor/run-20261128T193000Z/                     modes-of-reasoning run: raw passes, audits, final snapshot
crates/                                        main closure (7 counted M0 crates + uncounted xtask):
  fquarry-wire/    canonical JCS, FMT-ENV-1 envelope, NoClaimFlags, FMT-CORPUS-1, step-log wire DTOs
  fquarry-core/    units, time, ids, money, claim/contract, refusal registry, data_contract
  fquarry-ledger/  CAS, journals, fenced cells, forecast_registry, fault matrix, clean-host restore, replay
  fquarry-runtime/ asupersync Cx intake, subprocess supervision (WorkerRegion), 1,000-seed LabRuntime harness
  fquarry-sealer/  separate OS principal custody, Ed25519 challenge-response IPC, 6-channel disclosure harness
  fquarry-verify/  offline verifier, trust root, known-answer batteries (incl. GATE-WALL-01), stage designs, collect/assemble
  fquarry-cli/     robot-first CLI (all 40 M0 verbs wired via registries/verbs.toml)
  xtask/           scope/allowlist/stack-use/refusal-codegen/e2e-log tooling (uncounted)
ingest/                                        ingest closure (2 counted M0 crates):
  crates/fquarry-mirror/  non-agent Week-1 source capture & raw CAS mirror
  crates/fquarry-ingest/  dialect quarantine, PII/suppression screens, CAS adoption, MVC-0 compile/audit
oracle/                                        dev-only oracle closure (1 counted M0 crate: fquarry-oracles)
registries/                                    canonical TOML registries (verbs, refusals, scope, sources, dialects,
                                               forecast_lanes, m0_week1_mirror, rider_dispositions,
                                               stage_designs, power_register, m0_stage_keys)
tools/oc/                                      isolated python3 -I operating-characteristic & GATE-VERIFY-02 plan lint scripts
tests/e2e/                                     BD-017 hash-linked e2e harnesses and M0 collector/assembly drivers
planning/
  plan_parts/      the plan's source parts; assemble_plan.py builds the plan from these
  research/        nine research reports (R1–R8) and their evidence rows
  brenner/         Brenner hypothesis session: design passes B1–B8, cross-exams X1–X8, ADJ rulings, probe scripts
  idea_wizard/     30 → 5 → 15 idea generation
  mor/, mor_case_parts/   marching orders and case-file sources for the MOR run
  review/          every review round and integration log (R1–R8X, EXT1, BEADS_R1–R3, I1–I10)
  beads_build*/    generated bead bodies used for the one-time import
  tools/           assembler, register generator and audits
  PLAN_SPINE.md, STATE.md
```

*Status note (plan §0.4, ADJ-R1-3).* Observed at commit `e44ef91` on 2026-12-25 and 26:

- The tests pass in all three closures: 1,680 in `main`, 200 in `ingest` and 13 in `oracle`, with 11 ignored and
  none failed. `cargo check` and `cargo clippy -- -D warnings` exit 0 in `main` and `ingest`, and
  `cargo fmt --check` exits 0 in all three.
- 37 of the 40 M0 `required_exit_stages` have a `Pass` from `fquarry-verify`, which ran as another OS user than the
  one that made the bundle. One operator owns both users, so these receipts show separate custody and a rerun, not
  a second implementation.
- One of the 37 is not for `e44ef91`. GATE-VERIFY-04, the reproduction on a clean host, stopped there because the
  evidence bundle left out two source registries. `75309f5` repairs that and passed.
- Three stages have none yet. GATE-LIC-01 and GATE-DATA-01 wait for the owner's licence signatures, and GATE-DATA-03 has
  to be run again once they exist. The third is the M0 collection itself (GATE-VERIFY-01, BD-068): a rehearsal held
  the milestone for the stages that lacked a receipt and signed nothing.

A capability is *implemented* only when all seven conditions of plan §0.4 hold. The gate receipt is one of them.

`planning/brenner/` also contains the session's own local git directory and bead workspace (prefix `bb`). Its
files are tracked here, but its `.git` directory is not.

## Working with the plan and beads

Read `AGENTS.md` first. To find and pick up work:

```bash
br ready --json          # unblocked beads
bv --robot-triage        # graph-aware triage (never run bare `bv`; it opens a TUI)
br show <id> --json      # one bead, self-contained: background, acceptance, tests, dependencies
```

To change the plan, edit `planning/plan_parts/` and rebuild. Do not edit the assembled file.

```bash
python3 -I planning/tools/assemble_plan.py --check   # build and lint without writing
python3 -I planning/tools/assemble_plan.py           # write COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md
python3 -I planning/tools/gen_registers.py planning/plan_parts
python3 -I planning/tools/audit_fallbacks.py
python3 -I planning/tools/audit_surface.py
```

Every load-bearing statement in the plan carries a label: FACT (with an anchor), DESIGN (with an ADR), HYPOTHESIS
(with a test), TARGET (with a gate) or OPEN (with an owner and a fail-closed default).

## How the plan was made

The plan was built over 2026-11-25 to 2026-11-29 by a lead Claude Code session with Codex and Gemini panes under
NTM. The steps were:

1. nine research reports;
2. a 983-row evidence case file with an independent re-check of 145 rows;
3. a Brenner hypothesis session (eight design passes, eight cross-examinations and the lead's adjudication);
4. an idea wizard and a modes-of-reasoning analysis with independent claim audit;
5. part writers, followed by six review rounds plus an external deep review;
6. conversion to beads and three polishing rounds;
7. a final cross-model check.

[CHANGELOG.md](CHANGELOG.md) has the timeline, and plan §0.2 has the method.

## License

MIT with the OpenAI/Anthropic Rider. See [LICENSE](LICENSE).
