# R4 — franken_accounting as FrankenAggregates' book of record, and the aggregates domain pack

**Question.** How should FrankenAggregates (FAG) use franken_accounting (FA) as its book of record? What do FA, FrankenMining (FM) and FrankenForestry (FF) actually provide or plan? What must an *aggregates* domain pack contain under current U.S. GAAP, SEC and tax rules? That covers its chart, posting intents, known-answer tests, owned subledgers, bridge contract and upstream asks.

**Pins read.**
- franken_accounting `455fd0fd` (2026-11-28 11:59 −0500). The FA working tree is at `a9b50b3e`, one commit ahead, with local edits to `README.md` and 26 other files. Every FA anchor below is therefore read with `git show 455fd0fd:<path>`. The plan, `AGENTS.md`, `Cargo.toml` and `franken-stack.lock` are byte-identical between the pin and the working tree (`git diff --quiet`).
- franken_mining `f3134cb2`. Its plan and lock are clean against the pin.
- asupersync `22b64e628`.
- franken_forestry: working tree 2026-11-28 (not a git repo).
- Domain research: `DR1` = `deep-research-results-chatgpt.md`, `DR2` = `deep-research-results-chatgpt-jeprompt.md`.

**Method and its limits.**
- I re-verified every code fact at the pins with `git show`/`git grep` (read-only; no builds, no cargo).
- Starting point: FF's `planning/research/R4_franken_accounting_and_forestry_pack.md`, which was written at FA `86f817fa`. §2.2 lists what still holds and what is now wrong.
- Two delegated research agents in this session read primary sources:
  - federal tax: Cornell LII statute text including the 2025 amendments, eCFR, irs.gov PDFs;
  - FY2025 Forms 10-K and Q4-2025 8-K releases of Vulcan (VMC), Martin Marietta (MLM), Knife River (KNF) and CRH, fetched from EDGAR.
- Rows marked **†** are agent-verified on the primary source. I spot-checked §613(a), (b)(6) and (b)(7) on Cornell LII, and 20 quotes in the saved 10-K text: `scratchpad/sec/*.txt` (this session; full path in the digest).
- The session's web-search budget ran out mid-task. Two planned sub-studies (FASB codification text; state severance and sales tax) were therefore done by direct fetch of known primary URLs only.
- The FASB Codification is paywalled. ASC paragraph text is therefore **FACT[U]** unless a 10-K shows the company applying it.

**Labels.**
- FACT: verified, with an anchor.
- FACT[U]: cited, but not verified against the primary source.
- DESIGN: a proposal.
- HYPOTHESIS: names its test.
- TARGET.
- OPEN.

Anchors take the form `repo/path:line @ commit`.

---

## 1. Executive summary

1. **FA is still a mechanical ledger with no domain-pack concept.** That is a FACT: `git grep -i "domain.pack"` finds nothing at `455fd0fd`. The plan's anti-goals exclude ERP inventory workflow, "a tax engine or a GAAP interpreter" (`franken_accounting/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENACCOUNTING.md:49 @ 455fd0fd`). The aggregates pack therefore belongs wholly to FAG, as the mining pack does to FM and the forestry pack to FF (DESIGN).

2. **FA's maturity at the pin is RED, and its scale is unproven.**
   - The README's last verified status is "Verified at 46e48c36102d (2026-11-23): RED" (`README.md:16 @ 455fd0fd`).
   - Vision rows V34 (performance; "0/20 `slo.toml` rows active") and V38 (real-book operability) are UNPROVEN (plan `:1598`, `:1602`).
   - The workspace is 1,177,197 Rust lines with 7,530 test attributes, across 3,404 commits (FACT, `git grep -c` at pin).
   - FAG must pin, run its own acceptance suite, and keep an outbox fallback (DESIGN).

3. **Linking FA as a crate is infeasible on runtime grounds as well as doctrine.**
   - FA pins asupersync `78b64636` (0.5.0) (`franken-stack.lock @ 455fd0fd`).
   - The suite pin `22b64e628` is asupersync **0.7.0**, 4,053 commits later (FACT, `git rev-list`).
   - The bridge must therefore be a subprocess (`fa --json`, optionally `fad`) plus a signed intent outbox, as FM decided (FM plan `:4307–4315`, `:6247–6257 @ f3134cb2`) and FF adopted (ADR-ACCT-01, FF plan `:5036`). DESIGN.

4. **The cheap fix for site and SKU dimensions in feeds: the CLI's external-feed rows accept only `entity` and `party`.**
   - `fa subledger detail` admits exactly `source_digest, account, side, amount, entity, party` and refuses any other field with "unsupported field" (`crates/fa-cli/src/external_subledger.rs:60–71, 104–115 @ 455fd0fd`).
   - The kernel struct already carries `dimensions: Vec<(u32, VId)>` (`crates/fa-journal/src/external_subledger.rs:46–52`).
   - FF left this OPEN (OPEN-ACCT-2, FF plan `:5225`). The answer at this pin is **no**.
   - Ordinary `fa post` legs *do* take all eight dimension kinds (`README.md:2566`).
   - Interim DESIGN: post monthly summaries as `PostEntry` intents with full dimensions plus the Merkle-folded Workpaper as evidence. Ask FA (P0, low cost) to accept registered dimension kinds in feed rows.

5. **FA has no mass or volume unit, but it already has mass conversion laws.**
   - `units.toml` holds 13 units: 8 currencies, BTC, ETH, SHARE, and single-sided HOUR and EACH (`registries/units.toml:13–123`).
   - `conversion_laws.toml` registers `TroyOuncesToGrams`, `AvoirdupoisOuncesToGrams` and `GramsToKilograms` against codes (`XAU_OZ`, `OZ`, `GRAM`, `KG`) that are not in `units.toml` (`registries/conversion_laws.toml:41–76`).
   - The ask is therefore narrow: add unit rows for the short ton, tonne and cubic yard, and exact laws for ST→kg and yd³→m³.
   - Ton↔yd³ must never be a law, because it is a measured stockpile density (DESIGN; DR1:124).

6. **Freight is the defining revenue question, and the three U.S. majors are not comparable.**
   - Vulcan: freight and delivery revenue is in total revenues, its cost is in cost of revenues, and it is "accounted for as a fulfillment activity". Consolidated freight was $1,008.3M of $7,941.1M in 2025 (FACT, `vmc10k.txt:2888,2897`).
   - Martin Marietta "elected the delivery to be a fulfillment activity" and is principal, with gross presentation (FACT, `mlm10k.txt:8417`).
   - Knife River's ASP "includes freight and delivery and other revenues" (FACT, `knf10k.txt:1003`).
   - CRH books "haulage costs" in SG&A (FACT†).
   - The pack must type every price metric by its definition (DESIGN).

7. **Vulcan's headline unit metrics cannot be reproduced to the cent from its own rounded table.**
   - 2,568.3 ÷ 226.8 gives $11.32/t, against the reported $11.33.
   - The table is consistent only with unrounded shipments in (226.764, 226.781] Mt (FACT inputs `vmc10k.txt:1690–1705`; computed KAT-AGG-14).
   - Honest scoring must therefore carry interval arithmetic for any metric rebuilt from published figures (DESIGN).

8. **Segment freight and aggregates exceed consolidated amounts by intersegment flows.**
   - Aggregates-segment freight was $1,215.2M against $1,008.3M consolidated, a $206.9M difference: intersegment freight plus freight to remote yards, "eliminated at the consolidated level" (FACT, `vmc10k.txt:1674–1680`).
   - Vulcan's aggregates intersegment sales were $497.1M, made "at local market prices" (FACT, `vmc10k.txt:2846,3984`).
   - About 35% of Knife River's aggregates were used internally (FACT, `knf10k.txt:401`).
   - Internal transfer pricing is therefore first-order: it sets segment margins, the elimination, and the §613 gross income from mining (see 11).

9. **Inventory policy differs by major.**
   - Vulcan uses LIFO "for most of our inventories". Its LIFO reserve was $407.8M (FACT, `vmc10k.txt:2564,2947`).
   - Martin Marietta uses standard cost ≈ FIFO. It reserves finished goods "in excess of one year's sales using an average of the last two years of sales", with a net allowance of $(487)M (FACT, `mlm10k.txt:8508`; amount FACT†).
   - Knife River uses average cost; CRH uses FIFO or weighted average (FACT†).
   - **None of the four discloses stockpile survey or density methods, by-product or fines costing, or abnormal-capacity policy** (FACT†, "NOT FOUND"). The pack must define them as policy objects (DESIGN).

10. **Production-phase stripping is an inventory cost; pre-production stripping is capitalized.**
    - ASC 930-330-25-1 (EITF 04-6) is FACT[U] for the codification text.
    - Vulcan applies it: production stripping $124.6M is inventoried; capitalized pre-production stripping is $137.9M net, amortized by unit of sales (FACT, `vmc10k.txt:2675–2676`).
    - Martin Marietta capitalizes a new pit "in a separate and distinct area" (FACT, `mlm10k.txt:8544`).

11. **Percentage depletion depends on end use, so every ticket must carry an end-use class.**
    - §613(b)(6)(A) gives 5% to "gravel, … sand, … and stone (except stone described in paragraph (7))".
    - §613(b)(7) gives 14% to limestone, dolomite, granite, calcium carbonates and others, "except that … the percentage shall be 5 percent … when used, or sold for use, … as rip rap, ballast, road material, rubble, concrete aggregates, or for similar purposes" (FACT, Cornell LII 26 USC 613, fetched 2026-11-28).
    - The allowance is capped at 50% of taxable income from the property and floored at cost depletion (FACT, §613(a)).
    - Purchased transportation to customers is excluded from gross income from mining (FACT†, Reg. §1.613-4(e)(2)).
    - The ticket schema must therefore carry `end_use_class`, and the pack must handle the representative field price when stone is consumed internally (FACT†, §1.613-4(c)(1); DESIGN).

12. **Percentage depletion is material in the majors' tax rate reconciliations.**
    - Vulcan: "Tax benefit of depletion" $(43.1)M, (3.1)% (FACT, `vmc10k.txt:3258`); "our largest permanent item" (FACT†).
    - Martin Marietta: "Effects of statutory depletion" $(38)M, (3.1)% (FACT, `mlm10k.txt:12783`; amount FACT†).
    - FA's book-to-book reason codes are a **closed Rust enum of nine**, none of which fits depletion (`crates/fa-statements/src/concordat.rs:45–64 @ 455fd0fd`). Asking for registry-driven reason codes is P1.

13. **The 2026 depreciation regime is settled by P.L. 119-21.**
    - 100% bonus depreciation is permanent for property acquired after January 19, 2025, with a 40%/60% transition election (FACT†, §168(k); Notice 2026-11).
    - §179 for 2026: $2,560,000, phasing out above $4,090,000 (FACT†, Rev. Proc. 2025-32 §4.24).
    - The §448(c) small-business threshold for 2026 is $32,000,000 (FACT†).
    - §163(j) again adds back depreciation, amortization and depletion (FACT†).
    - The new §168(n) "qualified production property" excludes "production" other than agricultural and chemical, so quarrying almost certainly does not qualify (FACT† statute; application OPEN).

14. **Severance taxes on aggregates are mostly county-option and quantity-based, so their base is production, not sales.**
    - Minnesota (§298.75): county option, "21.5 cents per cubic yard or 15 cents per ton of aggregate material excavated", paid quarterly (FACT, revisor.mn.gov, amended 2026).
    - Ohio R.C. 5749.02: 2¢/ton on sand and gravel and on limestone or dolomite, effective 2025-09-30 (FACT, codes.ohio.gov).
    - Other states are FACT[U] or OPEN (§2.8.12).
    - The production subledger must therefore feed the tax pack (DESIGN).

15. **Sales tax on delivery is jurisdiction-specific.**
    - Texas: seller-billed delivery charges are taxable "even if stated separately" (FACT, 34 TAC §3.303(a) via LII).
    - California excludes separately stated post-sale carrier charges up to cost (FACT, Reg. 1628(a), (b)(2)).
    - KAT-AGG-01 shows the same $25,500 invoice taxed on $25,500 in Texas and on $18,500 in California.

16. **FA's review rule is mechanical independence, not humanity.**
    - The external-feed kernel refuses a review whose principal equals the uploader's `retrieved_by`, and that is the whole check (`crates/fa-journal/src/external_subledger.rs:354–362 @ 455fd0fd`).
    - The Agent profile cannot commit to trunk (FA-REF-013; `cli.rs:10831`).
    - In **Sim**, FAG can satisfy FA honestly with a world-owned **Referee** principal and world-signed third-party documents. These must be labelled "referee-reviewed, not human-audited", following FA's own wording that fixture approvals "are same-harness fixture roles, not independent human audits" (`README.md:748`). DESIGN.

17. **Nothing of FM's bridge exists yet, so FAG inherits a design, not code.**
    - At `f3134cb2` there is no `fmine-fa-bridge`, `fmine-metalacct` or `fmine-acctpack` crate (FACT, `git ls-tree`). `fmine-verify/CONTRACT.md:69` defers the FA check "once WP-13 (`fmine-fa-bridge`) lands".
    - FM's synthetic book folds with SHA-256 (`crates/fmine-gen/src/fa_book.rs:7,161`), whereas FA's accumulator is BLAKE3 (plan `:869`).
    - FM's own pin `FD-FA-00` is `git:41363acb`, older than this survey's (`franken_mining/franken-stack.lock:31–39`).
    - DESIGN: one suite-wide FA conformance suite and pin for FM, FF and FAG.

18. **The aggregates pack has 20 parts and 16 known-answer tests.** The tests (§3.10) are computed with exact rationals and half-even rounding:
    - freight gross vs net with sales tax;
    - joint cost three ways (RSV, physical, by-product);
    - abnormal capacity;
    - survey true-up;
    - book UoP depletion with a mid-year reserve revision;
    - §613 at 5%, 14% and a weak year;
    - ARO layers;
    - minimum royalty recoupment;
    - intersegment elimination;
    - rebate;
    - excess stockpile;
    - PPA (goodwill as a DTL artefact);
    - Vulcan metric interval;
    - severance.

---

## 2. Detailed findings

### 2.1 franken_accounting at `455fd0fd`

**Subsystems** (FACT, plan headings): Folio, posting kernel (§5, `:405`) · Abacus, exact money (§6, `:515`) · Almanac, time, periods, close (§7, `:557`) · Palimpsest, amendments and restatements (§8, `:607`) · Docket, evidence (§9, `:668`) · Canon, rules and typed intents (§10, `:700`) · Lantern, forensics (§11, `:769`) · Statements and Concordat, multi-book and consolidation (§12, `:829`) · Notary, proofs and bundles (§13, `:857`) · Steward, governance and SoD (§14, `:895`) · Teller, API, CLI, MCP and `fad` (§15, `:925`) · determinism doctrine (§16, `:1090`).

**Workspace** (FACT, `git ls-tree`/`git grep -c` at pin):
- 31 crates. The largest are `fa-cli` (233,850 lines), `fa` (217,764), `fa-journal` (202,391) and `fa-verify` (150,162).
- `fa-money` is 9,931 lines and `fa-canon` 5,133.
- `fa-steward` is 107 lines and `fa-escrow` 390, so both subsystems are thin.
- Toolchain: `nightly-2026-08-31` (`rust-toolchain.toml`).
- Pins: frankengraphdb `1f854205` and fastmcp-rust `1fd4b6c4` (=0.12.0) (`franken-stack.lock`).

**Money and decimals.**
- FACT: `pub struct Amount { pub unit: UnitId, pub mantissa: i128 }` (`crates/fa-money/src/amount.rs:30–33`).
- FACT: scale is fixed per immutable unit version. Legs carry a side plus a non-negative mantissa. Overflow is a refusal (plan §4.4 `:359`).
- FACT: floats are banned from any amount path (plan §1 item 4, `:73`).
- FACT: there are 9 rounding laws (HalfUp … AwayFromZero) (`registries/rounding_laws.toml:12–52`).
- FACT: the plan's *regime* laws (`SwissFiveRappen`, `TaxAuthority(jurisdiction, rule)`, plan `:527`) are **not registered**. `TaxAuthority` exists only as an `IssuedTo` audience (`crates/fa-journal/src/issuance.rs:80–87`).
- FACT: six allocation laws: LargestRemainder, ProRataResidualToNamed, Waterfall, Tiered, EqualSplitResidualFirst, ByUnitsThenValue (`registries/allocation_laws.toml:8–63`).
- FACT: four lot laws: FIFO, LIFO, SpecificId, WeightedAverage. LIFO is admitted only for `["US-GAAP", "US-TAX"]` and refused for IFRS under IAS 2.25 (`registries/lot_laws.toml:25–33`).

**Canon.**
- FACT: amount expressions are only `Literal | Resource | Input | Slot | Add | Sub | Scale{num/den const}` (`crates/fa-canon/src/ir.rs:60–83`).
- FACT: rules produce only `Original | Adjusting` (`:185–188`).
- Consequence (FACT-derived): Canon does account determination only, and FAG computes every amount, exactly as FM concluded (FM plan `:4298`).

**Periods.**
- FACT: calendars are `Monthly12`, `Weeks445|454|544`, `Week5253` and `Custom`, plus Adjustment, Opening and Closing periods (plan §7.2 `:577`).
- FACT: states are `Future → Open → SoftClosed → Closed → Locked`, with reopen by case (`registries/period_states.toml`; plan `:581`).
- FACT: there are 15 posting classes and 16 control classes (`registries/entry_classes.toml`). The FF R4 said 15 control classes; the pin has 16.

**Entities.**
- FACT: one functional currency per book; `legal_entity` is a balancing dimension (plan §0.4 decision 1 `:55`).
- FACT: eight further dimension kinds: `cost_center, department, project, product, region, fund, grant, segment` (`crates/fa-model/src/ids.rs:444–484`).
- FACT: nine instrument kinds, with no FixedAsset or Derivative (`crates/fa-model/src/rea.rs:99–110`).
- FACT: eight REA event kinds (`Sale, Purchase, Receipt, Payment, Shipment, Return, Accrual, Depreciation`) and no `Custom` (`rea.rs:707–716`).

**Consolidation.**
- FACT: `fa consolidate` "Nothing is posted"; it is a deterministic read over one multi-entity book. Cross-book consolidation, translation and CTA, and posted eliminations "stay with fa-76hy" (`crates/fa/src/consolidation.rs:1–20`).
- FACT: "a sale into inventory leaves unrealized profit, which consolidation does not eliminate yet" (`:206`). Goodwill is "not modeled yet" (`:209`). Multi-parent ownership is refused (`:366`).
- FACT: the plan's target is `ConsolidationRun` with `Elimination` entries, including unrealized profit in inventory (plan §12.3 `:841`).

**Tax.**
- FACT: FA computes no tax (plan `:49`).
- FACT: typed invoice and bill lines carry a separately declared `tax_amount` and `tax_account`, and "no rate or tax treatment is inferred" (`README.md:519–524`).
- FACT: tax books are `AdjustmentLayer(of)` books (plan §12.2 `:837`), whose wiring is PARTIAL under V27 (`:1591`).

**Bundles and verification.**
- FACT: `.fab` bundles contain the manifest, in-scope entries, provenance closures, inclusion proofs against a signed checkpoint, register fold proofs, and statement rows with certificates. They are deterministic, and producer and time sit in a detached `ProductionReceipt` (plan §13.2 `:871`).
- FACT: `fa-verify` is std-only with its own BLAKE3 and Ed25519 (`:873`).
- FACT: the README reports `fa bundle produce` and offline checks (`README.md:27`).

**CLI and daemon contract.**
- FACT: robot envelope `{"v":1,"event","book","coordinate","data","certificate","warnings","next_actions"}` (Appendix D `:2860`).
- FACT: exits are 0, 2–8; "`1` is never emitted" (`:2862`; `registries/exit_codes.toml`).
- FACT: refusals carry `FA-REF-NNN` with `what_failed/why/fix` (`:2864`).
- FACT: `fad serve|status|stop` is "the only long-running process; `fa` auto-routes to it" (`:985`). A second writer is `FA-REF-018 LEASE_HELD` (`:2885`).
- FACT: a dry run "publishes nothing and consumes no idempotency key" (`README.md:1793`).
- FACT: file I/O is "confined to the caller's working directory or the daemon's configured file root" (`README.md:1935–1936`).
- FACT: entry identity is `vid(Entry) = H(book ‖ principal_scope ‖ idempotency_key)` (FM plan `:4347` quoting FA §4.9).

**Registries** (FACT): 89 verbs (`registries/verbs.toml`); 71 Lantern procedures, including `expense.capitalization`, `aging.inventory`, `cutoff.period_boundary`, `recon.intercompany` and `duplicates.*` (`registries/procedures.toml`); 75 invariant clauses live and 8 dormant (`registries/invariants.toml`). Document kinds number 22, including `ReceivingReport`, `Rate`, `Disclosure`, `Workpaper` and `Spreadsheet`. Provenance grades are `ThirdPartySigned, Connector, HumanUpload, AgentUpload, Generated` (`registries/evidence_policy.toml:42–137`).

**Limits** (FACT): `max_legs_per_entry = 4096`, `max_evidence_per_entry = 1024`, `max_batch_entries = 8190` and `max_close_run_tasks = 16` (`registries/limits.toml:25,64,100,200`). External feeds allow ≤128 detail rows, ≤32 summary legs and ≤8,192 bytes (`crates/fa-journal/src/external_subledger.rs:38–40`).

**Asset schedules.**
- FACT: "Source-bound finite straight-line depreciation and amortization" with kinds Depreciation and Amortization, up to 1,200 periods (`crates/fa-model/src/asset_cost.rs:1,18,23–25`).
- FACT: "Immutable terms cannot be amended" (`crates/fa/src/asset_cost.rs:82`).
- FACT: there is no depletion or units-of-production code anywhere in `crates/` (`git grep -i depletion` returns nothing).

### 2.2 The forestry R4 against this pin

| FF R4 claim (at `86f817fa`) | At `455fd0fd` | Label |
|---|---|---|
| No domain-pack concept | Still none | FACT |
| 13 units, no mass | Still 13; but mass *conversion laws* exist for unregistered codes | FACT (new nuance) |
| 8 dimension kinds; 8 event kinds; no Custom | Unchanged (`ids.rs:444`, `rea.rs:707`) | FACT |
| Canon: constant scale only | Unchanged (`ir.rs:60–83`) | FACT |
| FA offers `TaxAuthority(jurisdiction, rule)` rounding (FF R4 §2.8) | **Wrong at this pin.** Plan-only; not in `rounding_laws.toml` | FACT (correction) |
| 72 of 83 invariant clauses live | 75 live, 8 dormant | FACT (update) |
| 15 control classes | 16 | FACT (update) |
| CLI external-detail dimensions beyond entity/party: open | **Refused**: whitelist `source_digest…party` | FACT (closes FF OPEN-ACCT-2) |
| `max_close_run_tasks = 16` | Unchanged (`limits.toml:200`) | FACT |
| Consolidation read-only; no unrealized-profit elimination; multi-parent refused | Unchanged (`consolidation.rs:1–20,206,366`) | FACT |
| README RED at `46e48c36` | Still the latest verified status | FACT |
| ~1.18M lines; ~7,500 tests | 1,177,197; 7,530 | FACT |

### 2.3 Extension points: what FAG can do without FA changes

**Journaled in-book data (no FA change).** All of these are FACT via FF R4 §3.1, re-checked against the registries above:
- chart accounts;
- dimension values and hierarchies;
- parties and legal entities, with `OWNS` and `CONTROLS` edges;
- Canon `RuleVersion`s;
- `StatementDefinition`s;
- lot policies;
- straight-line asset schedules;
- recurring schedules;
- capabilities;
- documents and attestations.

**Compiled registries (each needs an upstream change):** units, conversion laws, rounding laws, reason codes, document kinds, dimension kinds, event kinds, instrument kinds, procedures and limits.

**The pack pattern** (DESIGN, per FF R4 §3.1 and FM §21.5). The client ships:
1. a chart and dimension map applied by schema intents;
2. Canon account-determination rules;
3. engines that compute every amount;
4. a bridge;
5. controls over certified reads;
6. an upstream-ask register, with an interim posture for each ask.

### 2.4 The external-subledger seam and the review rule

**How the seam works** (FACT, plan §5.6 `:479`). An externally fed subledger "posts a summary entry that must name the detail batch digest it summarizes". Its detail "is not in the book at all", so there is no second posting universe.

**The feed's limits** (FACT):
- The summary must equal "the complete gross detail fold by account, unit, side and dimensions" (`crates/fa-journal/src/external_subledger.rs:341–345`).
- Feed rows carry only entity and party dimensions (§1 item 4).
- Each feed/batch key is consumed once (refusal FA-REF-192 `fix` text, `registries/refusal_catalog.toml:1218–1226`).

**The independence test** (FACT, `external_subledger.rs:354–362`). The review attestation must:
- be `Reviewed` over the exact Workpaper document;
- come from a principal different from `document.retrieved_by`.

That is the whole kernel test. Who may hold that principal (Human versus service) is enforced elsewhere, by profiles and tokens, and SoD authentication is PARTIAL under V19 (plan `:1583`).

**What this means for FAG:**
- **Sim mode** (DESIGN): a Referee principal holds the review capability. It belongs to the world harness, never to the scored agent.
- **Shadow and Real modes** (DESIGN): reviews come from real humans.
- Any FAG control report labels FA's SoD evidence HYPOTHESIS-grade until V19 closes, as FM does (FM plan `:4302`).

### 2.5 FrankenMining's FA usage (`f3134cb2`)

**Doctrine** (FACT, FM plan `:4270–4289`):
- "FA is FrankenMining's only book of record";
- FM owns estimates;
- no second posting universe;
- policy choices are versioned objects with approvers;
- agents prepare, humans authorize.

**Facts table** (FACT, `:4291–4303`), written at FA `53c6e953`. Among its rows:
- debug-build post latency 118 ms → 439 ms over 300 posts;
- no plugin or pack concept.

**Transport** (FACT, `:4307–4315`): `fad` plus `fa --json` subprocess, with a "signed intent outbox" and identical intent bytes and keys on both paths. Embedded `fa::Book` is used only in `tools/fa-conformance`.

**Granularity** (FACT, `:4326–4335`):
- One summary per (site, flow family, month, book), with flow families `ore`, `wip`, `fg` and `cost`.
- Truck-, assay- and shift-level postings are prohibited.

**Merkle fold** (FACT, `:4337–4347`):
- Each detail row's `source_digest` is the MMR root of the FM ledger slice that folds to it.
- Overflow splits by `cost_center`, then `product`.
- Key grammar: `fmine1:<book>:<slot_kind>:<site>:<family|step>:<period>:g<gen>`.
- Slot automaton: `Planned → Prepared → Imported → Reviewed → Planned@FA → Committed`. Exits 3 and 7 go to `Refused`, exit 6 to `Replan`, a timeout to `Indeterminate`. Drift is reversal plus replacement in an open period, and `Adjusting EstimateChange` in a closed one (`:4350–4361`).

**Evidence triple** (FACT, `:4363–4370`): a Workpaper, at least one non-self-sourced document, and an independent `Reviewed` attestation.

**Acceptance suite** (FACT, `:4382–4398`): FA-ACC-01…13, including:
- ACC-09: p99 ≤ 2 s/post at 10⁵ entries (TARGET);
- ACC-11: a second `fad` is refused;
- ACC-12: 1,000 LabRuntime kill seeds.

**KILL-1** (FACT, `:4400–4407`): monthly-only posting; then "a FrankenMining-local certified ledger with FA as a draft adapter … Never fork FA, never build a GL."

**Review bottleneck GB-28** (FACT, `:4699–4715`): t(n) = 0.118 s + 1.07 ms·n. Daily review gives ρ ≈ 7.5 and monthly ρ ≈ 0.25. "The binding server is the human reviewer."

**The 17-part pack** (FACT, `:4439–4461`). Parts 1–3 (inventory subledger, production cost, stripping), 4 (UoP DD&A), 6 (ARO), 7 (impairment), 9 (royalties), 11 (mining taxes), 13 (capital projects), 14 (non-GAAP metrics), 15 (reserves register), 16 (chart and rules) and 17 (close) all map directly to aggregates. Parts 5 (E&E), 8 (concentrate QP pricing) and 10 (hedging) are weak or absent in aggregates (DESIGN judgment).

**Suite postures** (FACT, `:6173–6188`): consume, subprocess, lift, oracle, pattern. "FA through `fad` + `fa --json`". "No FA crate appears anywhere in the FrankenMining graph" (`:6247–6257`).

**FD-FA-00** (FACT, `franken-stack.lock:31–39`): posture `subprocess`, pin `git:41363acb`, `confined_to = ["fmine-fa-bridge"]`, fallback "Signed canonical intent outbox … zero FA crates in Cargo graph". Asks FD-FA-01…16 are at plan `:8762–8777`.

**What exists in code** (FACT): none of the bridge or pack crates. FM has 613,917 Rust lines and 1,503 commits at the pin. `fmine-metrics` exists.

### 2.6 FrankenForestry's FA usage (working tree 2026-11-28)

**§25** (FF plan `:4966–5233`):
- ADR-ACCT-01: subprocess plus outbox; FA linking rejected (`:5036–5039`).
- ADR-ACCT-02: monthly summaries with the evidence triple (`:5040–5046`).
- ADR-ACCT-03: key `fforest1:…:g<gen>:p<part>`, one FA intent per part (`:5047–5055`).
- ADR-ACCT-04: money-only legs until units exist (`:5056–5058`).
- ADR-ACCT-05: typed, dated tax rules; an unverified rule runs in Sim only (`:5059–5061`).
- ADR-ACCT-09: the pack computes REIT→TRS unrealized-profit elimination (`:5076–5080`).
- ADR-ACCT-10: each FA call runs in a fresh working directory, as `document add → post --dry-run --plan-out → commit --plan`; an unknown outcome is reconciled by key, never by resend (`:5081–5091`).
- FA exit → fforest exit translation (`:5132–5143`).
- Known answers KA-ACCT-1…3 to the cent (`:5197–5205`).
- OPEN-ACCT-2 (dimensions) and OPEN-ACCT-4 (lookup by key) (`:5225–5227`).
- All FACT.

**§34** (`:8213–8290`):
- ADR-FA-05: the bridge calls one FA build. Its revision, `fa` binary digest and exit-table digest are checked before every call (`:8224–8229`).
- GATE-FA-01: 13 bridge cases (`:8240–8250`).
- KILL-FA-BRIDGE (`:8252–8254`).
- UA-FA-1…8 (`:8285–8286`).
- All FACT.

**For FAG** (DESIGN): adopt ADR-ACCT-01/02/03/05/10 and ADR-FA-05 verbatim in spirit. Replace forestry content with aggregates content, and add the Sim Referee (§3.4).

### 2.7 Version skew

FACT:
- asupersync `22b64e628` declares `version = "0.7.0"`.
- FA's lock pins `78b64636` = 0.5.0, an ancestor 4,053 commits earlier (`git merge-base --is-ancestor`).
- FM had already found a similar two-runtime split for frankensim, which linked asupersync 0.6.0 against fgdb, FA and fastmcp on 0.5.0 (FM plan `:6195–6197`).

**HYPOTHESIS H-SKEW.** A FAG crate on asupersync 0.7.0 cannot share a `Cx` with an FA crate on 0.5.0. *Test:* a `cargo metadata` spike in a separate clone shows two `asupersync` package ids. This was not run: cargo is forbidden here.

**DESIGN.** Treat FA as a binary, whatever the spike shows.

### 2.8 U.S. rules for aggregates, with verified anchors

#### 2.8.1 Revenue: freight, principal vs agent, presentation

**Standard** (FACT[U], ASC text not verified):
- ASC 606-10-25-18A: shipping and handling *before* control transfers is a fulfillment activity.
- ASC 606-10-25-18B (ASU 2016-10): when shipping occurs *after* control transfers, an entity "may elect to account for shipping and handling as activities to fulfill the promise to transfer the good".
- Principal vs agent: ASC 606-10-55-36 to 55-40 (control-based, with indicators).
- ASC 606-10-32-2A: election to exclude sales taxes from the transaction price.

**Practice** (FACT):
- Vulcan: freight "accounted for as a fulfillment activity", with costs in cost of revenues (`vmc10k.txt:2888`). Control passes "when … shipped/delivered" (FACT†).
- Martin Marietta: "elected the delivery to be a fulfillment activity … acts as a principal … presented gross" (`mlm10k.txt:8417`). Cost of revenues includes internal freight (to yards) and external freight (to customers) (FACT†). 2025 external freight expense was $387M (FACT†).
- Knife River: revenue recognized on delivery; no freight policy found (FACT†).
- CRH: haulage in SG&A (FACT†).

**DR1/DR2 context:**
- FACT: Vulcan says "Approximately 80% of our total aggregates shipments are delivered exclusively from the producing location to the customer by truck" (`vmc10k.txt:532`).
- FACT, owner's research: a delivered invoice of "$30 per ton delivered versus $20 FOB" must not be read as $10 of margin (DR2:108).

**Non-GAAP metrics:**
- Vulcan freight-adjusted revenues = segment sales $6,297.2M − freight $1,215.2M − other $96.6M = $4,985.4M. On 226.8M t that is $21.98/t (FACT, `vmc10k.txt:1670–1680`).
- Vulcan cash gross profit = gross profit $1,964.8M + DDA&A $603.5M = $2,568.3M, reported as $11.33/t. Freight-adjusted cash cost is $10.65/t, defined *by subtraction* (FACT, `:1690–1705`).
- Martin Marietta reports an ASP of $23.30/t but does not define it. Revenue per ton is $25.21 (FACT† / DERIVED†).
- Knife River's ASP of $18.99 *includes* freight (FACT†).
- CRH gives no per-ton metric; its reserves section uses a $19.0/t Americas price (FACT†).

#### 2.8.2 Variable consideration

**Standard** (FACT[U]):
- ASC 606-10-32-5 to 32-9 cover discounts, rebates, price concessions, incentives and penalties, estimated by expected value or most likely amount.
- The constraint is at 32-11/12; consideration payable to a customer at 32-25.

**Practice** (FACT):
- CRH: "Goods are often sold with discounts or rebates based on cumulative sales over a period … most-likely amount or expected value" (`crh10k.txt:1889`).
- Vulcan "do[es] not offer discounts for early payment"; product revenue is "the fixed invoice amount" (FACT†).
- Martin Marietta: "Pricing escalators included in multi-year infrastructure contracts" (FACT†).
- Knife River lists "index pricing" as variable consideration (FACT†).

**DESIGN.** A fuel surcharge set per load from a published index at shipment is fixed at the point of sale, so it is not an estimate. An escalator on future deliveries is priced when delivered. Volume rebates are true variable consideration with a cumulative catch-up (KAT-AGG-10).

#### 2.8.3 Inventory (ASC 330)

**Standard** (FACT[U]):
- ASC 330-10-30-1: cost includes expenditures to bring an item to "its existing condition and location". Freight to distribution yards is therefore inventoriable.
- ASC 330-10-30-3 to 30-7 (FAS 151): fixed overhead is allocated on *normal capacity*; unallocated overhead from abnormally low production or idle plant is expensed; abnormal freight, handling and spoilage are expensed.
- ASC 330-10-35-1B: lower of cost and NRV for FIFO and average cost. 35-1C: lower of cost and market for LIFO.
- A write-down creates a new cost basis with no reversal (330-10-35-14).
- ASC 270-10-45-6 allows planned seasonal volume variances to be deferred at interim dates when they are expected to be absorbed within the year. This is relevant to winter shutdowns.

**Joint and by-products** (FACT[U]). ASC 330 prescribes no method. Practice allocates joint cost by relative sales value at split-off, or credits by-product NRV against joint cost.

**What the majors disclose:**
- FACT: Vulcan uses LIFO, with a $407.8M reserve. A LIFO liquidation reduced 2025 cost of revenues by $4.6M (FACT†). Idle facilities expense was $56.2M, outside cost of revenues (FACT, `vmc10k.txt:1614–1618`).
- FACT: Martin Marietta's excess-quantity allowance rule (`mlm10k.txt:8508`).
- FACT†: none of the four discloses survey, density, fines or abnormal-capacity policy.

**Owner research** (FACT, DR1):
- "the plant co-produces a slate" (`DR1:120`);
- the reconciliation identity is "opening surveyed tons + production − scaled shipments − internal use − disposal = closing surveyed tons ± measured reconciliation variance", and "Shrinkage" must not be "a permanent plug" (`DR1:124`);
- three errors to avoid: loading fixed cost onto a low-value coproduct, overproducing to cut absorbed unit cost, and claiming automation savings without spend falling (`DR1:132`).

#### 2.8.4 Stripping and development (ASC 930)

**Standard** (FACT[U]):
- ASC 930-330-25-1: production-phase stripping costs "are variable production costs that shall be included in the costs of the inventory produced".
- The production phase begins when saleable minerals are extracted.

**Practice:**
- Vulcan, Martin Marietta and Knife River policies are FACT (`vmc10k.txt:2675–2676`, `mlm10k.txt:8544`, `knf10k.txt:2489`).
- Knife River capitalizes development "when reserves are determined to be proven or probable … ceases when production commences" (FACT†).
- CRH: no policy found (FACT†).

#### 2.8.5 Reserves, depletion and S-K 1300

**Book depletion** (FACT):
- Vulcan uses unit of sales on "estimated recoverable units" (`vmc10k.txt:2589`). Leased reserves are carried as intangible "contractual rights in place" (`:2592`).
- Martin Marietta uses units of production on P&P "on a quarry-by-quarry basis". Knife River also uses P&P. CRH uses P&P net of residual value, on in-situ reserves (all FACT†).
- Reserves (FACT†): Vulcan 16.6 Bt; Martin Marietta ~16.9 Bt, "net tons after … losses"; Knife River 1.3 Bt; CRH 27.5 Bt total, with aggregates 23.8 Bt.

**S-K 1300** (FACT, Cornell LII 17 CFR 229.1300/1302/1303, fetched 2026-11-28):
- "Proven mineral reserve is the economically mineable part of a measured mineral resource". "Economically viable" uses "a discounted cash flow analysis".
- The QP "must use a price … that provides a reasonable basis" and must be "current as of the end of the registrant's most recently completed fiscal year". No trailing average is mandated (§229.1302(e)(4)).
- Disclosure "must be based on and accurately reflect information … prepared by a qualified person" (§229.1302(a)(1)).
- A technical report summary is required on first disclosure or "material change" (§229.1302(b)(2)).
- Registrants with two or more properties give a summary that includes "aggregate annual production … three most recently completed fiscal years" (§229.1303).
- "Industrial mineral" appears in the QP-experience definition, so aggregates are in scope.

**Interplay** (DESIGN). The QP's year-end price and reserve estimate set next year's depletion denominator, applied prospectively (`EstimateChange`, never a restatement). A control reconciles depletion-base tons to disclosed P&P tons by property, with typed exceptions: leased versus owned, and in-situ versus recoverable.

#### 2.8.6 AROs and reclamation (ASC 410-20)

**Standard** (FACT[U]):
- Initial recognition at fair value when incurred (410-20-25-4), capitalized into the asset.
- Accretion is an operating item, not interest (410-20-35-5).
- Upward revisions form layers at the current credit-adjusted risk-free rate (35-8).

**Practice:**

| Company | ARO balance | Accretion | Other movements | Bonds / where costs sit |
|---|---|---|---|---|
| Vulcan | $456.5M | $20.7M | — | $1,059.8M of surety bonds (FACT†); accretion "through charges to operating expenses" (FACT, `vmc10k.txt:2678`) |
| Martin Marietta | $353M | — | Revisions $(81)M | ARO costs in "Other operating income, net" (FACT†) |
| Knife River | $78.8M | — | — | — (FACT†) |
| CRH | $436M | — | — | Accretion "through charges to Cost of revenues" (FACT†) |

Where ARO costs sit is therefore not comparable either.

#### 2.8.7 Leases, royalties and VPPs

**Standard** (FACT[U]): ASC 842-10-15-1 excludes "leases to explore for or use minerals, oil, natural gas, and similar nonregenerative resources, including … rights to use the land in which those natural resources are contained".

**Practice:**
- Vulcan: "Mineral leases are exempt from balance sheet recognition" (FACT, `vmc10k.txt:2584`). Minimum royalties total $260.1M and royalty spend was $128.6M (FACT†).
- Martin Marietta: royalty agreements "prescriptively excluded from the scope of ASC 842 … tons produced, tons sold or total sales dollars and also contain minimum payments". Royalty expense was $104M (FACT, `mlm10k.txt:15766`).
- Recoupment and impairment of advance royalties: none of the four discloses it (FACT†). Policy object (DESIGN).

**Vulcan VPPs** (FACT, `vmc10k.txt:2904–2910`):
- Volumetric production payments sold in 2012–13 for $226.9M.
- Revenue is recognized "on a unit-of-sales basis".
- Vulcan is "exclusive sales agent" for the purchaser's share, which is excluded from revenue.

That is a pack part (DESIGN) and a `Recognize` ask (FA V09 open, plan `:1573`).

#### 2.8.8 Impairment (ASC 360, ASC 350)

**Standard** (FACT[U]): ASC 360-10-35-17/21/23 — undiscounted recoverability test, triggering events, lowest-level asset groups.

**Practice:**
- Vulcan: "in markets where we do not produce downstream products … the individual aggregates operation or a group of aggregates operations". In vertically integrated markets, "the cash flows of our downstream and upstream businesses are not largely independently identifiable" (FACT†).
- Knife River groups assets by "local market" (FACT†).
- DESIGN: asset-group topology is a policy object tied to the market graph.

#### 2.8.9 Acquisitions and PPA (ASC 805)

**Standard** (FACT[U]):
- Asset acquisition vs business: the ASU 2017-01 screen at 805-10-55-5A.
- Mineral rights are tangible (EITF 04-2; ASC 805-20-55-37).
- Deferred taxes on basis differences: 805-740-25-3.

**Practice:**
- Vulcan values reserves at Level 3 by "lost profits approach and/or an excess earnings approach" (FACT, `vmc10k.txt:2118`).
- Vulcan's 2024 goodwill "primarily represents deferred tax liabilities generated from carrying over the seller's tax basis". Wake Stone and Superior: consideration $2,103.8M, DTL $(309.9)M, goodwill $327.4M (FACT†).
- Martin Marietta / Blue Water: $2,050M, with "mineral reserves of $1.9 billion" and goodwill $262M (FACT†).
- Knife River / Strata: $445.0M, goodwill $147.0M (FACT†).

KAT-AGG-13 reproduces the "goodwill is a DTL artefact" mechanism.

#### 2.8.10 Segments, intersegment transfers, eliminations

**Standard** (FACT[U]):
- ASC 280-10-50-22: disclose intersegment revenues.
- ASU 2023-07: significant segment expenses.
- ASC 810-10-45-1: eliminate intra-entity profit on assets remaining in the group.

**Practice:**
- Vulcan's intersegment aggregates sales are at "local market prices … excluded from total revenues": $497.1M in 2025 (FACT, `vmc10k.txt:2846,3984`).
- Martin Marietta's "Interproduct revenues" are aggregates sold to its downstream line (FACT, `mlm10k.txt:2908`): East $(27)M, West $(260)M (FACT†).
- Martin Marietta's ASU 2023-07 expense categories: labor, raw materials, DD&A, energy, external freight, other (FACT†).
- Knife River records intersegment sales "as if … to third parties" (FACT†).

#### 2.8.11 Federal income tax

**Rates and caps** (FACT, Cornell LII; spot-checked):
- §613(b)(6)(A) is the 5% category.
- §613(b)(7) is 14%, with the 5% aggregate-use exception and its bid proviso.
- §613(a) caps the allowance at 50% of taxable income from the property, "computed without allowance for depletion and without any deduction under section 199A".

**Other code provisions** (FACT†):
- §613(b)(5): 7.5% for clay or shale used as sintered or burned lightweight aggregate.
- There is no chemical-grade limestone category. Cement-kiln feed is 14%, with the mining cutoff before the kiln (§613(c)(4)(F)).
- Calcining is not mining (§613(c)(5)).
- Mining transportation is limited to 50 miles (§613(c)(2)).

**Regulations** (FACT†):
- Crushing, sizing, drying and washing are mining under Reg. §1.613-4(f)(5).
- Hauling to customers is nonmining (§1.613-4(d)(3)(i)).
- Gross income uses the actual price where the sale is at the mining cutoff (§1.613-4(b)(1)). Otherwise it uses the representative market or field price (§1.613-4(c)(1)), or proportionate profits (§1.613-4(d)(4)).
- Delivered prices are reduced by purchased transportation (§1.613-4(e)(2)).
- Cost depletion: units remaining include units sold in the year (Reg. §1.611-2(a)).
- A statement must be attached to the return (Reg. §1.613-6).
- IRS Pub. 535 was discontinued after 2022.

**Other federal provisions** (FACT†):
- The §291(a)(2) 20% cutback applies to iron ore and coal only.
- §57(a)(1) excess depletion is a preference for non-corporate owners only.
- CAMT (§55/§56A/§59(k)) uses book depletion. NSSGA's claim that OBBBA preserves percentage depletion in AFSI is not supported by the enacted §56A: CONFLICT, OPEN.
- §616/§617, with a 30% cutback and 60-month amortization for corporations (§291(b)).
- §468 elective reclamation reserve.
- §263A applies to produced property, with depletion "only properly allocable to property that has been sold" (Reg. §1.263A-1(e)(3)(ii)(J)).

**2026 figures:** see §1 item 13.

#### 2.8.12 State and local severance or production taxes

| State | Tax | Base and rate | Levied by | Label |
|---|---|---|---|---|
| MN | Aggregate material production tax, Minn. Stat. §298.75 | 21.5¢/yd³ or 15¢/t *excavated*; importers too; quarterly, due the 14th day after quarter end; 15% of proceeds to a pit-restoration reserve | County option | FACT |
| OH | Severance tax, R.C. 5749.02 | Sand and gravel 2¢/t; limestone or dolomite 2¢/t; clay, sandstone, shale, gypsum, quartzite 1¢/t; eff. 2025-09-30 | State | FACT |
| KY | Natural resources severance and processing tax, KRS 143A | % of gross value (rate unverified) | State | FACT[U] |
| TN | County mineral severance tax, T.C.A. §67-7-201 et seq. | Per ton (cap unverified; Justia 403) | County option | FACT[U] |
| WV | Severance tax, W. Va. Code §11-13A-3 (limestone/sandstone) | % of gross value (rate unverified; site refused connection) | State | FACT[U] |
| LA, AR, AL | Severance on sand, gravel, stone, shell | Per ton (unverified) | State or local acts | OPEN |
| CA | SMARA reporting fee, PRC §2207 | Per-ton fee to a cap | State | FACT[U] |
| TX | No aggregate severance tax; Aggregate Production Operation registration under Water Code ch. 28A | Fee | State | FACT[U] |

#### 2.8.13 Sales and use tax on delivered aggregates

FACT:
- **Texas**, 34 TAC §3.303(a): seller-billed delivery charges are taxable "even if stated separately", regardless of whether the seller's own vehicle or a carrier delivers. Carriers that only transport do not collect (b).
- **California**, Reg. 1628:
  - (a): separately stated carrier or mail charges are excluded, up to "the cost of the transportation to the retailer";
  - (b)(2): delivery by the retailer's own facilities is excluded only if the charge is separately stated, direct to the purchaser and incurred after the sale, capped at "a reasonable charge";
  - (b)(3)(D): with own-facility delivery, title passes at destination unless a prior written agreement says otherwise.

FACT[U]:
- Florida Rule 12A-1.045 implements §§212.02 and 672.319/.401, the UCC shipment terms (rule text not retrieved).
- SSUTA includes delivery charges in "sales price" by default, with member-state options.
- Contractors who incorporate materials into realty are generally the consumers (Texas lump-sum contracts; California Reg. 1521).
- Government exemptions generally do not pass to contractors.

---

## 3. Implications for FrankenAggregates — DESIGN

### 3.1 Doctrine (adopting FM §21.1 and FF §25)

**D-1.** FA is the only book of record. FAG never displays a balance as authoritative; it cites an FA certificate (G-AGG-1, the analogue of G-BULL-1).

**D-2.** FAG owns physical and commercial truth:
- tickets, tons, surveys, densities;
- yields, freight legs, prices;
- reserves (from the QP), and estimates.

**D-3.** No second posting universe. Detail stays in FAG subledgers and enters FA as reviewed, Merkle-committed summaries.

**D-4.** Every judgment is a named, versioned `PolicyObject` with an approver (§3.8). A computation that needs a missing one is refused (as FF 508).

**D-5.** Agents prepare. In Shadow and Real, humans review and approve. In Sim, the world's Referee reviews and the scored agent never holds review or approve capabilities.

**D-6.** Tax rules are typed and dated (FF ADR-ACCT-05). A `FACT[U]` rule runs in Sim only.

**D-7.** Scores derive from FA-certified statements plus FAG physical ledgers, never from FAG's own money arithmetic. This is what makes agent scoring honest: an agent cannot inflate profit by editing a local number.

### 3.2 Crates (placeholder prefix `fagg-`)

| Crate | Owns | Talks to FA? |
|---|---|---|
| `fagg-tickets` | Scale-ticket register, load-out, shipments, pricing, billing composition | No |
| `fagg-freight` | Haul legs, carrier settlement, owned fleet, freight revenue and cost, principal/agent tags | No |
| `fagg-invacct` | Production, joint-cost engine, stockpile perpetual, surveys, NRV, excess, LIFO | No |
| `fagg-minprop` | Reserves link (S-K 1300), book depletion, stripping and development, royalties, VPP, ARO | No |
| `fagg-tax` | Federal (§611–613, §263A, §168), state severance and sales tax, ASC 740 schedules | No |
| `fagg-acctpack` | Chart spec, dimension map, Canon rules, StatementDefinitions, policy objects, close orchestrator, controls | No (emits intents) |
| `fagg-metrics` | Freight-adjusted ASP, cash GP/t, cash cost/t, mix-adjusted price, QoE flags | Reads certificates via bridge |
| `fagg-fa-bridge` | `fa --json` subprocess, outbox, slot automaton, pin digests, exit translation | **Only FA client** |

INV-AGG-1: no `fagg-*` dependency closure contains an `fa`/`fa-*` package. This is checked in CI as in FF GATE-FA-02.

### 3.3 Subledgers FAG must own

**(A) Tickets → shipments → invoices (`fagg-tickets`).**

The ticket record is the atomic commercial fact. Each ticket carries:
- `ticket_id` (site-sequenced, gap-checked);
- `site`, `scale_id`, `scale_cert_ref` (the legal-for-trade certificate);
- `gross`, `tare` and `net` in pounds or short tons, with an exact integer scale;
- `truck_id`, `carrier_id` and `hauler_type` (`Own | ThirdParty | CustomerPickup`);
- `product_sku`, `spec_ref` and `end_use_class` (`§613_5pct | §613_14pct | §613_7_5pct | NonMining`);
- `customer_id`, `job_id`, `po_ref`, `ship_to` and `haul_zone`;
- `price_basis` (`FOB | Delivered`), `unit_price` and `freight_rate`;
- `surcharges[]` (fuel, minimum-load, detention);
- `tax_jurisdiction` and `exemption_cert_ref`;
- `internal_transfer_to` (own ready-mix, asphalt or contracting job);
- `signed_by` (the world scale-house key in Sim; a connector in Real).

The pipeline runs in this order:
1. Tickets group into shipments, where a job-day is the natural unit.
2. Shipments group into invoices under each customer's billing-cycle policy: per ticket, daily, weekly, job or monthly statement.
3. Credit memos, rebates and retainage are applied on top.

Controls include:
- ticket ↔ invoice ↔ AR;
- ticket ↔ freight settlement;
- sequence gaps (as Lantern `numbers.sequence_gaps`);
- duplicate tickets (`duplicates.*`);
- cutoff at the period boundary (`cutoff.period_boundary`).

**(B) Production → inventory (`fagg-invacct`).** It records:
- belt-scale production by (site, plant, SKU, shift), feed tons and plant runtime;
- the joint-cost pool by (site, month), with variable and fixed costs and normal capacity;
- allocation under the `JointCostPolicy`;
- the stockpile perpetual by (site, pile, SKU): opening + production + transfers in − shipments − internal use − disposal ± survey true-up = closing;
- surveys: volume, density test, moisture, surveyor, and uncertainty;
- NRV by SKU and site;
- the excess/obsolete allowance;
- optional LIFO pools.

Inventory identity INV-AGG-2: the tons identity closes exactly each period. A survey variance is booked to a named variance account with its evidence and never to a plug. The cumulative signed variance is monitored (HYPOTHESIS H-SURVEYBIAS, tested by a sign test or e-process on the per-pile variance series, with α = 0.05 per year).

**(C) Freight (`fagg-freight`).** Each haul leg is (ticket, carrier, mode `Truck|Rail|Barge|Ocean`, origin, destination, distance, cost basis, billed freight, fuel surcharge, owned-fleet allocation). It also covers:
- the carrier settlement statement;
- internal freight to yards and terminals, which is capitalized into inventory at the yard under ASC 330-10-30-1;
- external freight;
- intersegment freight, eliminated at consolidation (as Vulcan's $206.9M difference).

The principal/agent tag is set per arrangement by the `FreightPresentationPolicy`.

### 3.4 Book topology and modes

**Books.** One USD book per primary basis (US GAAP), with `legal_entity` balancing, and a tax layer per filer. A management or segment layer carries transfer-priced intersegment revenue and the elimination column. These layers run as **full books** until FA surfaces `AdjustmentLayer` wiring (V27 PARTIAL); this follows FM §21.3.2.

**Internal transfers.**
- Within one legal entity, the GAAP book records transfers **at cost**, as a site-to-site or segment inventory transfer with no revenue.
- The management book records them at the market transfer price, with an elimination.
- Across legal entities (for example a separate RMX subsidiary or a JV), the GAAP book uses an `INTERCOMPANY_WITH` pair key. `fa consolidate` handles balances. The pack computes the unrealized profit in inventory and posts it in a consolidation layer, citing the FA certificate (as FF ADR-ACCT-09).

**Modes:**

| Mode | Third-party documents | Reviewer | Approver | Label on outputs |
|---|---|---|---|---|
| **Sim** | Signed by world counterparties (scale house, carriers, customers, bank, surveyor, QP); grade `ThirdPartySigned`/`Connector` | Referee principal (world-held token) | Referee or Controller fixture | "referee-reviewed; not human-audited" |
| **Shadow** | Real connector feeds | Named human | Named human | "shadow book; not statutory" |
| **Real** | Real | Human, independent of the preparer | Human; FA V19 must be closed | Statutory or analytical per FM §21.1(1) |

**Daily feedback without breaking review economics.**
- The agent commits **daily drafts** on an FA draft branch. The Agent profile may commit on drafts (FA-REF-013 allows draft commits).
- A month-end promotion is the reviewed path.
- **HYPOTHESIS H-DRAFTCOST.** Daily draft summaries for one site × 6 families stay under 30 min/day of writer time at 10⁵ entries. *Test:* FA-ACC-AGG-09 at the pin.

### 3.5 Chart-of-accounts extensions

Codes are placeholders. Site, SKU, market and segment travel as dimensions, not leaves, once FA admits feed dimensions. Until then they travel by the `PostEntry` path, which accepts dimensions (`README.md:2566`).

| Range | Leaf family | Notes |
|---|---|---|
| 1310 | Finished aggregates — stockpiles | `product` = SKU, `region` = site |
| 1315 | Aggregates at distribution yards, rail and port terminals | Includes capitalized internal freight |
| 1320 | WIP: surge and unscreened piles | |
| 1330 | By-product inventory at NRV | Only if `JointCostPolicy = ByProductNRV` |
| 1340 | Parts and supplies | Average cost (Vulcan, Martin Marietta practice) |
| 1350 | Allowance: excess or obsolete stockpiles (contra) | Martin Marietta-style |
| 1355 | LIFO reserve (contra) | Vulcan-style |
| 1360 | Downstream raw-material aggregates (at RMX or asphalt plants) | Where unrealized intersegment profit sits |
| 1510 | Land, surface (non-depletable) | |
| 1520 / 1525 | Depletable land: owned mineral reserves / accumulated depletion | UoP base |
| 1530 / 1535 | Leased mineral interests, "contractual rights in place" / accumulated amortization | Policy: PP&E (Martin Marietta, Knife River) or intangible (Vulcan) |
| 1540 / 1545 | Quarry development and pre-production stripping / accumulated amortization | Unit of sales over uncovered reserves |
| 1550–1580 | Fixed plant; mobile equipment; owned haul fleet; rail, dock and terminal | FA straight-line schedules for stable assets only |
| 1590 | CIP: sustaining / growth leaves | `project` = AFE |
| 1595 | Capitalized ARO cost | |
| 1710 | Advance or minimum royalties, recoupable | Impaired when unrecoverable |
| 1720 | Reclamation deposits and collateral | |
| 1800 / 1810 | Goodwill / intangibles (permits, customer, supply agreements) | |
| 2020 / 2030 | AP: haulers and carriers / accrued unbilled freight | |
| 2040 | Royalties payable | `party` = lessor |
| 2050 | Severance and production taxes payable | `party` = county or state |
| 2060 | Sales and use tax payable | Per jurisdiction |
| 2070 | Customer rebate (refund) liability | |
| 2080 / 2085 | Contract liabilities / VPP deferred revenue | |
| 2090 | Retainage payable (contracting) | |
| 2410 / 2420 | ARO current / non-current | Layers in `fagg-minprop` |
| 4010 | Aggregates product revenue (external) | |
| 4015 | Aggregates intersegment revenue | **Management book only** |
| 4020 | Freight and delivery revenue | Principal arrangements only |
| 4025 | Net freight commission | Agent arrangements only |
| 4030 | Other aggregates-derived revenue (tipping fees) | Excluded from freight-adjusted ASP (Vulcan) |
| 4040 / 4050 | Contracting / downstream product revenue | |
| 4090 | Rebates and discounts (contra) | |
| 5010 | Cost of aggregates sold (inventory relief) | |
| 5020 / 5025 | Third-party freight / owned-fleet delivery cost | |
| 5030 | Royalty expense | Per `RoyaltyCostPolicy` (produced → inventoried; sold → expensed) |
| 5040 / 5045 | Depletion / production depreciation | |
| 5050 | Unabsorbed fixed overhead (abnormal capacity) | ASC 330-10-30-7 |
| 5060 | Stockpile survey variance | Evidence-bound |
| 5065 | NRV and excess provisions | |
| 5070 | ARO accretion | `AroPresentationPolicy`: cost of revenues (Vulcan, Knife River, CRH) or other operating (Martin Marietta) |
| 5080 | Severance and production taxes | |
| 6310 | Idle facilities | Vulcan presents in other operating expense |
| 9xxx Statistical | Tons produced, shipped, in stock, excavated | **Only after FA ships ton units**; until then quantities live in FAG |

### 3.6 Dimension map (8 kinds; never `fund` or `grant`, per FM `:4299`)

| FA dimension | FAG meaning |
|---|---|
| `legal_entity` | OpCo, mineral-holding RealCo, TruckCo, RMX sub, JV |
| `party` | Customer, carrier or hauler, lessor or royalty owner, taxing county or state, supplier |
| `region` | State > market (the delivered-cost catchment) > site (quarry, pit, yard, terminal) > pit or bench |
| `product` | SKU family: clean stone, base, sand, manufactured sand, screenings, riprap, ballast; RMX and asphalt |
| `segment` | Aggregates / Asphalt / Concrete / Contracting (ASC 280); also the asset group |
| `cost_center` | drill/blast, load/haul, primary, secondary/tertiary, screen/wash, stockpile/reclaim, scale/load-out, maintenance, site G&A |
| `project` | AFE/CIP, acquisition, permit expansion, stripping campaign, construction job |
| `department` | §613 end-use class (5% / 14% / 7.5% / non-mining), so the tax book can fold by class |

**OPEN-AGG-DIM.** Sales-tax jurisdiction and haul zone need custom kinds (ask UA-AGG-9). In the interim they live in FAG only.

### 3.7 Posting-intents catalog

Key grammar: `fagg1:<book>:<slot_kind>:<site|market|txn>:<family>:<period>:g<gen>:p<part>` (FF FMT-FAKEY-1 pattern).

| Family | FA intent / verb | Class | Cadence | Evidence triple (non-self-sourced member) |
|---|---|---|---|---|
| `sales` | `RecordInvoice` per customer statement (native AR) **or** summary `PostEntry` | Original | Per invoice (≤ TARGET 2,000 per book-month) else monthly | Signed ticket register (Connector) |
| `cash` | `ApplyReceipt` | Original | Per receipt | Bank statement |
| `freight` | `RecordBill` (carrier) + summary of freight revenue and cost | Original | Per settlement / monthly | Carrier statement |
| `prodcost` | `PostEntry`: Dr inventory / Cr cost pools; unabsorbed to 5050 | Original | Monthly per site | Belt-scale and plant-runtime register; payroll; energy bills |
| `inv` | `PostEntry`: inventory relief to 5010 by SKU and site | Original | Monthly | Ticket register |
| `survey` | `PostEntry` to 5060 | Adjusting (`ManagementEstimate`) | Survey cycle (≥ quarterly) | Survey report + density lab certificate (ThirdPartySigned) |
| `nrv` / `excess` | `PostEntry` | Adjusting | Monthly / quarterly | Price evidence + sales history certificate |
| `depletion` | `PostEntry` (rate × tons computed in FAG) | Original | Monthly per property | QP reserve statement (Disclosure) + attest |
| `stripping` | Capitalize to 1540 / amortize | Original | Monthly | Engineering survey |
| `royalty` | `Accrue` / `RecordBill` | Original | Monthly | Lessor statement |
| `aro` | `Accrue` (accretion); revisions | Original / Adjusting `EstimateChange` | Monthly / on revision | Reclamation plan + estimate |
| `severance` | `Accrue` | Original | Per filing period | Return filed (Disclosure) |
| `rebate` | `Accrue`; catch-up | Original / Adjusting | Monthly | Contract |
| `interseg` | Management-book `PostEntry` + elimination | Original / Elimination (when posted elims exist) | Monthly | Transfer-price evidence (market index, comparables) |
| `depr` | `fa schedule asset` + `fa depreciate` | Original | Monthly | Asset invoice |
| `acq` | `PostEntry` with `fa allocate` (`ProRataResidualToNamed`, goodwill residual) | Original | Event | SPA, valuation report, closing statement |
| `impair` | `PostEntry` after `fa scenario` rehearsal | Original | Event | Valuation + approval |
| `tax` | Tax-layer entries | Adjusting / Original | Quarterly / annual | Computation workpaper + return |

Per-ticket, per-truck or per-shift posting is refused as `FAGG-REF-503` (G-AGG-5, the analogue of G-BULL-5).

### 3.8 Policy objects (each versioned and approved; a missing object is refused)

- **`FreightPresentationPolicy`**: {principal-gross / agent-net} per arrangement type. It also fixes `ShippingAfterControl = FulfillmentElection` (Vulcan, Martin Marietta practice) and the control point (`FOBPlant | Delivered`).
- **`JointCostPolicy`**: {RelativeSalesValue, PhysicalUnits, ByProductNRV(skus)}, plus the price basis for RSV and the split-off definition.
- **`NormalCapacityPolicy`**: normal feed t/month by plant; the band below which production is abnormal; seasonal deferral at interim dates (ASC 270).
- **`SurveyPolicy`**: survey cadence, density source (lab test vs table), the uncertainty model, and the true-up rule (always adjust to survey).
- **`ExcessInventoryPolicy`**: horizon (for example Martin Marietta's 1 year of 2-year average sales) and reserve percentage.
- **`InventoryCostFlowPolicy`**: {FIFO, Average, Standard≈FIFO, LIFO(dollar-value pools)} per book.
- **`DepletionPolicy`**: {UnitsSold, UnitsProduced}; base {P&P recoverable, P&P in-situ}; residual value; per property.
- **`LeasedReservePolicy`**: PP&E vs intangible "contractual rights".
- **`RoyaltyCostPolicy`**: inventoried on produced tons vs expensed on sold tons; recoupment window; impairment trigger.
- **`AroPresentationPolicy`**, and **`AssetGroupPolicy`** (market graph).
- **`TransferPricePolicy`**: market index source; the representative field price for §613.
- **`TaxRule` rows**: citation, status `Verified{url, fetched, quote_digest}` | `Unverified`, effective dates, filer kind (FF ADR-ACCT-05).

### 3.9 The aggregates pack: 20 parts

| # | Part | FAG computes | FA records via |
|---|---|---|---|
| 1 | Ticket, shipment and billing subledger | Tickets, cycles, credit memos, cutoff | `RecordInvoice`, or monthly summary |
| 2 | Pricing, rebates, surcharges, escalators | Price lists, quotes, tier accruals, catch-ups | Invoice lines; `Accrue`/Adjusting |
| 3 | Freight subledger and principal/agent | Freight revenue, cost, carrier AP, internal and intersegment freight | `RecordBill`, summaries |
| 4 | AR, credit, liens, retainage | Aging inputs, lien deadlines | Native AR + `aging.open_items` |
| 5 | Production and joint-cost engine | Absorption, normal capacity, co- and by-product | Monthly `prodcost` |
| 6 | Stockpile inventory: perpetual, survey, NRV, excess, LIFO | Tons identity, true-ups, provisions | `inv`, `survey`, `nrv` |
| 7 | Stripping and development | Production vs pre-production split | `stripping` |
| 8 | Mineral property, reserves link (S-K 1300) and book depletion | Rates from QP reserves, prospective revisions | `depletion`; `Disclosure` + attest |
| 9 | Leases, royalties, minimums, VPPs | Earned vs paid, recoupment, unit-of-sales release | `royalty`; VPP release (ask `Recognize`) |
| 10 | ARO and reclamation, bonding | PV, layers, accretion, settlement | `aro` |
| 11 | PP&E register, impairment, goodwill | Asset groups, recoverability, fair value | `depr`, `impair` |
| 12 | Acquisitions and PPA | Asset vs business, reserves FV, DTL, goodwill, measurement period | `acq` |
| 13 | Integration: transfers, segments, eliminations | Transfer prices, unrealized profit, ASC 280 tables | `interseg`; StatementDefinitions |
| 14 | Contracting (paving) revenue over time | Cost-to-cost progress, retainage, change orders | Invoices; contract assets and liabilities |
| 15 | Federal tax pack | §611–613 per property and end use; §263A; §168(k)/§179; §163(j); §616/617/291; §468; ASC 740; CAMT flag | Tax layer |
| 16 | State and local pack | Severance on production; SMARA-type fees; sales/use by jurisdiction; property tax | `severance`; invoice `tax_amount` |
| 17 | Chart, dimensions, Canon rules, StatementDefinitions | Data | Schema-control, `PolicyControl` |
| 18 | Metrics engine | Freight-adjusted ASP, cash GP/t, cash cost/t, mix-adjusted price, inventory-build flag, QoE | Certified reads |
| 19 | Close orchestrator and controls | §3.12 order, controls | Results as evidence |
| 20 | FA bridge | §3.11 | The only FA client |

### 3.10 Known-answer tests (exact rationals; half-even to the cent; script recomputed in this session)

**KAT-AGG-01: freight gross vs net, and sales tax.**
- Inputs: 1,000 t at $18.00 FOB plus $7.50/t billed delivery. The company arranges a third-party hauler at $7.00/t.
- Principal: revenue $18,000 + $7,500 = **$25,500**, freight cost $7,000.
  - Legs: Dr AR 25,500 / Cr 4010 18,000 / Cr 4020 7,500; Dr 5020 7,000 / Cr 2020 7,000.
- Agent (net): revenue **$18,500** (4010 18,000 + 4025 500).
- Freight-adjusted ASP is **$18.00** under both; revenue per ton is $25.50 (principal).
- Sales tax:
  - Texas base $25,500 → $2,103.75 at 8.25%;
  - California base $18,500 (freight excluded up to its $7,000 cost; the $500 excess is taxable) → $1,341.25 at 7.25%.
  - The rates are illustrative, not verified.

**KAT-AGG-02: joint cost of a co-product slate.**
- Inputs: joint cost $1,100,000. Slate: #57 40,000 t at $20; #8 20,000 t at $21; base 25,000 t at $13; screenings 12,000 t at $9; plus 3,000 t waste at $0. Sales value is $1,653,000.

| Product | RSV allocation | RSV unit cost | Physical-units allocation | By-product NRV method |
|---|---|---|---|---|
| #57 | 532,365.40 | 13.31 | 453,608.25 | 516,763.75 |
| #8 | 279,491.83 | 13.97 | 226,804.12 | 271,300.97 |
| Base | 216,273.44 | 8.65 | 283,505.16 | 209,935.28 |
| Screenings | 71,869.33 | 5.99 | 136,082.47 | Carried at NRV 102,000 |
| **Total** | 1,100,000.00 | | 1,100,000.00 | 998,000.00 + 102,000 |

- **RSV:** uses LargestRemainder; the margin is 33% on every product.
- **Physical units:** $11.34/t everywhere. Screenings then cost $136,082.47 against an NRV of 12,000 × ($9.00 − $0.50 load-out) = $102,000, so the **write-down is $34,082.47**. This is DR1:132's trap, made concrete.
- **By-product NRV:** screenings NRV of $102,000 is credited first, and $998,000 is split by RSV across the main products.

**KAT-AGG-03: abnormal capacity.**
- Inputs: fixed overhead $450,000/month; normal capacity 110,000 t feed; actual 60,000 t.
- Rate $4.09/t (exact 450,000/110,000).
- Absorbed **$245,454.55**; expensed to 5050 **$204,545.45**.
- At 100,000 t, within the normal band, the fixed cost would be fully absorbed.

**KAT-AGG-04: survey true-up.**
- Book closing tons = 52,000 + 40,000 − 38,500 − 3,000 internal = 50,500 t.
- Survey: 35,400 yd³ × 1.40 t/yd³ = 49,560 t.
- Variance −940 t (−1.86%) at a #57 unit cost of $13.309 → **−$12,510.59** to 5060.
- A density uncertainty of ±3% gives a survey band of [48,073.20, 51,046.80] t. The variance is inside measurement error, but it is still booked to the survey (D-3), and H-SURVEYBIAS tracks the series.

**KAT-AGG-05: production-phase vs pre-production stripping.**
- $180,000 of overburden in a production month joins the joint pool: $1.80/t on 100,000 t.
- $2,400,000 for a separate new pit goes to 1540 and amortizes at $0.20/t over 12,000,000 t uncovered.

**KAT-AGG-06: book depletion, units of sales, with a reserve revision.**
- Basis $60,000,000; P&P 75,000,000 t, so the rate is 4/5 = $0.80/t.
- H1: 1,000,000 t sold → $800,000.
- July 1 QP revision: +15,000,000 t. Remaining basis $59,200,000 over 89,000,000 t gives a rate of 296/445 ($0.66516…/t, kept exact).
- H2: 1,000,000 t → **$665,168.54**. Year total **$1,465,168.54**.
- No earlier entry changes (EstimateChange, prospective).
- Under `UnitsProduced` with 200,000 t of inventory build at $0.80, $160,000 of depletion sits in inventory.

**KAT-AGG-07: §613 percentage depletion.**
- Gross sales: 1,400,000 t FOB at $18 + 600,000 t delivered at $26 (incl. $8 purchased freight) = $40,800,000.
- Less purchased transportation $4,800,000 (§1.613-4(e)(2)) and royalties $2,000,000 (§613(a)) → gross income from the property **$34,000,000**.
- Mining costs $27,500,000 → taxable income from the property $6,500,000.
- 5% gives $1,700,000. The 50% cap is $3,250,000. Cost depletion is $8,000,000 ÷ 100,000,000 × 2,000,000 = $160,000.
- **Allowed: $1,700,000.**
- 14% variant (non-aggregate limestone use): $4,760,000, so the cap binds at **$3,250,000**.
- Weak year (mining costs $32,000,000): taxable income from the property $2,000,000 → cap and allowance **$1,000,000**.
- Illustrative ETR benefit at 21% × (1,700,000 − 160,000) = **$323,400** (treatment per `DepletionTaxDifferencePolicy`; OPEN).

**KAT-AGG-08: ARO.**
- $5,000,000 expected in 20 years at a credit-adjusted risk-free rate of 6% → PV **$1,559,023.63**.
- Year-1 accretion **$93,541.42**; asset depreciation $77,951.18/yr.
- Carrying amount after 5 years: $2,086,325.30.
- Year-5 upward revision of $1,000,000, 15 years out at 7%: new layer **$362,446.02**, with accretion of $25,371.22 in its first year.
- The original layer reaches $5,000,000.00 exactly at year 20.

**KAT-AGG-09: minimum royalty with recoupment.**
- Terms: $1.20/t; minimum $500,000/yr; 3-year recoupment.
- Year 1: 300,000 t earns $360,000; pay $500,000 → $140,000 to 1710.
- Year 2: 550,000 t earns $660,000; recoup $140,000, so pay **$520,000**. Expense $660,000.

**KAT-AGG-10: volume rebate.**
- $16/t list; 3% retrospective rebate at ≥ 100,000 t/yr. Q1: 30,000 t ($480,000); the most likely amount is threshold met.
- Revenue **$465,600**; rebate liability **$14,400**.
- If the Q3 forecast falls below the threshold, the cumulative catch-up reverses the liability (Adjusting).

**KAT-AGG-11: intersegment transfer and unrealized profit.**
- 10,000 t move from aggregates to own RMX at a market $20 (cost $13). RMX consumes 9,000 t; 1,000 t sit in RMX bins at period end.
- Segment books: aggregates revenue 200,000 and COGS 130,000; RMX COGS for aggregate 180,000.
- Elimination: Dr 4015 200,000 / Cr COGS 200,000; Dr COGS 7,000 / Cr 1360 7,000.
- Consolidated COGS **$117,000 = 9,000 × $13**. Inventory $13,000 = 1,000 × $13.

**KAT-AGG-12: excess stockpile (Martin Marietta rule).**
- On hand 180,000 t screenings at $6; 2-year average sales (70,000 + 50,000)/2 = 60,000 t.
- Excess 120,000 t → allowance **$720,000** at a 100% reserve parameter (the parameter is a policy; Martin Marietta discloses no percentage).

**KAT-AGG-13: PPA, with goodwill from carryover basis.**
- Consideration $500M. Fair values: reserves 380, plant 90, working capital 20, ARO −15, intangibles 25.
- Carryover tax bases: 60 / 40 / 20 / 0 / 0. DTL at 25% = **$95M**; net identifiable assets $405M; **goodwill $95M**.
- With stepped-up tax basis (asset deal), the DTL is $0 and goodwill is $0.
- This mirrors Vulcan's "goodwill primarily represents deferred tax liabilities" (FACT†).

**KAT-AGG-14: published-metric consistency interval (Vulcan 2025).**
- Using rounded tons, 2,568.3/226.8 = $11.32 ≠ the reported $11.33.
- The constraints FA-ASP $21.98, GP/t $8.66, cash GP/t $11.33 and tons rounding to 226.8 imply tons ∈ **(226.7637, 226.7815] Mt**.
- At 226.77 all three reproduce.
- Gate: a metric rebuilt from published inputs passes if its interval contains the reported value. Exact-cent equality is required only from FA-certified unrounded rows.

**KAT-AGG-15: severance.**
- Minnesota: 1,200,000 t excavated × $0.15 = **$180,000**/quarter; or 800,000 yd³ × $0.215 = $172,000.
- Ohio: 1,200,000 t × $0.02 = **$24,000**.
- Both bases are excavated or severed tons, not tons sold.

**KAT-AGG-16: FA conformance.** A 128-row feed, a 129-row feed, a feed row with `"region"`, and a reviewer equal to the uploader → accept; refuse (2); refuse (2, "unsupported field"); refuse (FA-REF-192).

### 3.11 The FA bridge contract

**What crosses to FA:**
- **Money summaries** per (book, entity, site or market, family, month). Each carries a BLAKE3 Merkle root of its FAG detail slice as `source_digest` (feed path) or as a Workpaper digest (`PostEntry` path).
- **Per-event entries** (§3.7).
- **Documents**: ticket registers (signed), carrier statements, survey and density reports, QP technical report summaries (S-K 1300), leases, royalty statements, reclamation plans and permits, tax returns, bank statements.
- **Schema and policy intents.**

**What comes back:** `EntryRef`s, plan and trial-balance certificates, refusals, statement issuances and `.fab` bundles. FAG stores them in content-addressed storage (CAS) and cites them. It never recomputes a balance as truth.

**Cadence:**
- Sim: daily draft commits plus month-end promotion.
- Shadow and Real: month-end, plus discrete events.
- Survey true-ups follow the survey cycle; tax entries follow the filing cycle.

**Form:**
- FA's intent JSON. Leg amounts are exact strings at the unit's scale (`"1234.56 USD"`); no float ever appears (FA-REF-100).
- Detail MIME `application/vnd.franken.subledger-detail.v1` on the feed path (`external_subledger.rs:37`).
- Key grammar per §3.7.
- Each call runs in a fresh working directory (FF ADR-ACCT-10; FA `README.md:1935`).

**Protocol:**
1. `fa document add … --grade <true origin> --json`.
2. `fa post --intent … --dry-run --plan-out`. This consumes no key (`README.md:1793`).
3. The outbox records `Sent`.
4. `fa commit --plan`.
5. A parsed success → `Committed`. Anything else → `Unknown`, reconciled by resubmitting the identical intent: same key and bytes give `already_recorded` (FM FA-ACC-02).
6. **Never send different bytes under the same key** (FA-INV-09, exit 6).

**Pin** (FF ADR-FA-05): FA revision, `fa` binary digest and `exit_codes.toml` digest are checked before every call.

**Exit translation:** as FF §25.4.

### 3.12 Acceptance suite and close order

**FA-ACC-AGG-01…13** = FM's FA-ACC-01…13 at FAG's pin, plus:
- 14: KAT-AGG-16;
- 15: a `PostEntry` summary with `region` and `product` dims → accepted, and `fa tb --dimension region=…` folds it;
- 16: the KAT-AGG-02/06/07/08 entries post and `fa replay` reproduces them byte-identically;
- 17: Referee independence — a reviewer equal to the uploader is refused;
- 18: no FA package in any `fagg` lock.

INT-FA-AGG-001 = all pass before any trunk posting.

**Close order** (16 tasks, so it fits `max_close_run_tasks = 16`):
1. bank;
2. ticket ↔ invoice ↔ freight reconciliation;
3. billing and rebates;
4. production cost and absorption;
5. surveys and true-ups;
6. inventory relief, NRV and excess;
7. stripping and depletion;
8. depreciation;
9. royalties and VPP;
10. ARO accretion;
11. severance and sales tax;
12. intersegment and unrealized profit;
13. consolidation (`fa consolidate --certify`);
14. tax provision;
15. statements and issuance;
16. metrics and QoE.

### 3.13 Upstream-ask register (drafted, not sent; dedupe with FM FD-FA-* and FF UA-FA-*)

| Ask | What | Why (anchor) | Interim posture | Shared with |
|---|---|---|---|---|
| UA-AGG-1 (P0) | Unit rows ST (short ton), TONNE, YD3 (+ M3), balanced and single-sided; exact laws ST→KG = 90718474/100000, YD3→M3 = 0.764554857984; never ton↔yd³ | `units.toml:13–123`; laws already reference `KG`/`GRAM` (`conversion_laws.toml:41–76`) | Money-only legs; tons in FAG and Workpapers; switch in the first open period, no back-posting (FM `:4377`) | FD-FA-01, UA-FA-1 |
| UA-AGG-2 (P0, cheap) | External-feed CLI rows accept registered dimension kinds | Kernel has `dimensions` (`external_subledger.rs:46–52`); CLI whitelist refuses (`fa-cli/src/external_subledger.rs:104–115`) | `PostEntry` summaries with dims + Workpaper evidence | FF OPEN-ACCT-2 |
| UA-AGG-3 (P0) | Posted eliminations incl. unrealized profit in inventory; multi-parent | `consolidation.rs:1–20,206,366` | Pack-computed elimination layer citing the FA certificate | FD-FA-02, UA-FA-3 |
| UA-AGG-4 (P0 for Real) | Authenticated SoD and delegated reviewer (V19) | plan `:1583` | Sim Referee; Shadow human; no Real | FD-FA-14, UA-FA-4 |
| UA-AGG-5 (P0 for scale) | V34/V38: post cost flat in book size | plan `:1598,1602`; FM GB-28 | Monthly summaries; ≤ 300 publications per book-month (FM KILL-1) | FD-FA-16 |
| UA-AGG-6 (P1) | Registry-driven book-to-book reason codes: `PercentageDepletionExcess` (permanent), `DepletionBasis`, `Sec263AUnicap`, `LIFOTaxBook`, `AROTaxTiming` | Closed enum of 9 (`concordat.rs:45–64`) | Nearest code + reason in the memo; schedule in FAG | FD-FA-10 |
| UA-AGG-7 (P1) | UoP / unit-of-sales depletion schedule kind with supersession | Straight-line, immutable (`asset_cost.rs:1`; `fa/src/asset_cost.rs:82`) | FAG computes; `PostEntry` | FD-FA-09, UA-FA-6 |
| UA-AGG-8 (P1) | Document kinds: ScaleTicketRegister, SurveyReport, DensityTest, TechnicalReportSummary, CarrierStatement, BillOfLading, RoyaltyStatement, ReclamationPlan, Permit | 22 kinds (`evidence_policy.toml:42–105`) | `ReceivingReport`/`Workpaper`/`Disclosure` + tag | FD-FA-08, UA-FA-8 |
| UA-AGG-9 (P1) | Custom dimension kinds (haul zone, sales-tax jurisdiction, pit/bench) | `ids.rs:444` | FAG-only | FD-FA-03, UA-FA-2 |
| UA-AGG-10 (P1) | `Recognize` multi-period release (VPP unit-of-sales) | V09 PARTIAL (plan `:1573`) | FAG computes each period's release | FF R4 ask 9 |
| UA-AGG-11 (P1) | Look up a committed entry by idempotency key | FF OPEN-ACCT-4 | Identical-intent resubmission | FF |
| UA-AGG-12 (P1) | CloseRun automatic tasks / cap > 16 | `limits.toml:200`; `fa-4o0` | 16-task order (§3.12) | FD-FA-12, UA-FA-5 |
| UA-AGG-13 (P2) | Registered `TaxAuthority` rounding laws (sales-tax bracket rules) | plan `:527` vs `rounding_laws.toml` | FAG rounds; FA records `tax_amount` | — |
| UA-AGG-14 (P2) | Dollar-value LIFO pool law | `lot_laws.toml` is item lots only | FAG LIFO engine; `Adjusting` | — |
| UA-AGG-15 (P1) | `PostBatch` with external-feed members | FM OPEN-B4-03 | Per-entry | FD-FA-15 |

**Suite-level DESIGN.** FM, FF and FAG should file **one** consolidated extractive-industries ask set: mass units, feed dimensions, posted eliminations, SoD, a depletion schedule, document kinds and reason codes. They should also share one FA conformance workspace and one FA pin.

### 3.14 Metrics and honest scoring

- Every metric carries {definition id, `rules_version`, basis (GAAP book certificate), freight treatment, rounding interval} (G-AGG-6, the analogue of G-BULL-6).
- The metric set:
  - freight-adjusted ASP (Vulcan definition);
  - all-in ASP (Knife River definition);
  - cash GP/t;
  - cash cost/t (by subtraction);
  - mix-adjusted price (DR2:96–100);
  - inventory-build flag (produced − shipped tons vs the change in absorbed cost);
  - unabsorbed overhead;
  - survey-variance series;
  - internal-transfer markup vs external price.
- QoE flags (DESIGN thresholds, TARGET):
  - (a) Δinventory tons > 10% of shipments while unit cost falls;
  - (b) internal transfer price > 1.05 × the external price for the same SKU and market;
  - (c) cumulative survey variance > 2σ of the measurement model;
  - (d) depletion rate change not traceable to a QP disclosure;
  - (e) freight margin > 15% of freight revenue under a "pass-through" description.

---

## 4. Risks, traps and OPEN questions

**Risks:**
- **R-1, FA maturity.** RED; V34/V38 UNPROVEN; SoD PARTIAL. *Mitigation:* pin, INT-FA-AGG-001, outbox, KILL rule as FM's KILL-1 and FF's KILL-FA-BRIDGE (never fork, never build a GL; fall back to a local exact ledger labelled "not booked").
- **R-2, Sim review semantics.** The Referee satisfies FA's mechanical independence (`external_subledger.rs:358`), but it is not a human audit. Every Sim output must say so. An agent that can obtain a Referee token breaks the whole scoring premise. *Test:* a capability-escalation fixture where the agent tries `fa attest review` → FA-REF-011.
- **R-3, Comparability traps.**
  - Freight inside or outside ASP;
  - haulage in SG&A (CRH);
  - ARO cost location (Martin Marietta);
  - leased reserves as intangibles (Vulcan);
  - reserves in-situ (CRH) vs net of losses (Martin Marietta).
  - Unit-of-sales vs units-of-production depletion changes inventory cost.
- **R-4, Transfer price.** One number drives three outcomes: segment margin, the unrealized-profit elimination, and the §613 representative field price for internally consumed stone. A gamed transfer price inflates aggregates margin and depletion.
- **R-5, Overproduction.** Absorption rewards building stockpiles (DR1:192). Scoring must use cash-based and inventory-neutral measures, plus the KAT-AGG-03 rule.
- **R-6, Tax-law drift.** OBBBA changed §168(k), §179 and §163(j) (FACT†). Every `TaxRule` row is dated; unverified rows are Sim-only.
- **R-7, Version skew.** asupersync 0.5 vs 0.7 (§2.7).
- **R-8, Digest mismatch.** FM's generator folds with SHA-256 while FA uses BLAKE3. FAG must use BLAKE3 Merkle roots, or document the digest algorithm per detail row.

**OPEN questions** (fail-closed default in parentheses):
- OPEN-AGG-1: verified text of ASC 606-10-25-18A/B, 330-10-30-3–7, 930-330-25-1, 842-10-15-1, 410-20-35-5, 805-20-55-37 and 810-10-45-1. The Codification is paywalled and search ran out. (Rules run Sim-only until quoted.)
- OPEN-AGG-2: is agricultural lime a "similar purpose" (5%) or 14%? How is percentage depletion apportioned for mixed-use sales from one property? (Refuse a mixed property without an adopted policy.)
- OPEN-AGG-3: the CAMT interaction, given NSSGA's claim versus §56A text (CONFLICT). (No CAMT benefit assumed.)
- OPEN-AGG-4: verified rates for KY, TN, WV, LA, AR and AL, and Florida's delivery rule. (Unverified → Sim-only.)
- OPEN-AGG-5: native AR vs external AR feed at what invoice volume. (Decided by H-DRAFTCOST and FA-ACC-AGG-09 results.)
- OPEN-AGG-6: does FA's `fa attest review` CLI impose a Human-profile requirement beyond the kernel's independence check? (Assume yes for Real.)
- OPEN-AGG-7: which FA pin is shared by FM, FF and FAG. FM pins `41363acb` and FF read `b91345bc`; this survey read `455fd0fd`.
- OPEN-AGG-8: ASU 2024-03 (DISE) disaggregation of depletion within cost of revenues; the effective date is FACT[U] (annual periods beginning after 2026-12-15).
- OPEN-AGG-9: ASU 2023-09 placement of "depletion" in the categorized rate reconciliation. (Follow the filer, as Vulcan shows a separate line.)

---

## 5. Evidence rows

| tmp-id | statement | anchor | label |
|---|---|---|---|
| E01 | FA has no domain-pack concept | `git grep -i "domain.pack"` empty @ 455fd0fd | FACT |
| E02 | FA anti-goals exclude "a tax engine or a GAAP interpreter" and ERP inventory workflow | franken_accounting/COMPREHENSIVE_PLAN…:49 @ 455fd0fd | FACT |
| E03 | Latest verified README status is RED at 46e48c36 (2026-11-23) | franken_accounting/README.md:16 @ 455fd0fd | FACT |
| E04 | V34 Performance UNPROVEN, 0/20 slo rows active | plan:1598 @ 455fd0fd | FACT |
| E05 | V38 Real-book operability UNPROVEN | plan:1602 @ 455fd0fd | FACT |
| E06 | FA Rust source totals 1,177,197 lines | `git grep -c '' 455fd0fd -- '*.rs'` | FACT |
| E07 | FA has 7,530 test attributes | `git grep -c '#[test…'` @ 455fd0fd | FACT |
| E08 | FA history has 3,404 commits at the pin | `git rev-list --count 455fd0fd` | FACT |
| E09 | FA pins asupersync 78b64636, version 0.5.0 | franken_accounting/franken-stack.lock @ 455fd0fd | FACT |
| E10 | asupersync 22b64e628 is version 0.7.0 | asupersync/Cargo.toml @ 22b64e628 | FACT |
| E11 | 78b64636 is an ancestor of 22b64e628, 4,053 commits earlier | `git merge-base`/`rev-list` in asupersync | FACT |
| E12 | Amount is `{unit: UnitId, mantissa: i128}` | crates/fa-money/src/amount.rs:30–33 @ 455fd0fd | FACT |
| E13 | units.toml registers 13 units (8 currencies, BTC, ETH, SHARE, HOUR, EACH) | registries/units.toml:13–123 @ 455fd0fd | FACT |
| E14 | Conversion laws reference XAU_OZ/OZ/GRAM/KG codes absent from units.toml | registries/conversion_laws.toml:41–76 @ 455fd0fd | FACT |
| E15 | Eight non-entity dimension kinds incl. fund and grant | crates/fa-model/src/ids.rs:444–484 @ 455fd0fd | FACT |
| E16 | Eight REA event kinds; no Custom | crates/fa-model/src/rea.rs:707–716 @ 455fd0fd | FACT |
| E17 | Canon amount nodes: Literal, Resource, Input, Slot, Add, Sub, Scale | crates/fa-canon/src/ir.rs:60–83 @ 455fd0fd | FACT |
| E18 | Canon rules produce only Original or Adjusting | ir.rs:185–188 @ 455fd0fd | FACT |
| E19 | External feed limits 128 rows / 32 legs / 8,192 bytes | crates/fa-journal/src/external_subledger.rs:38–40 @ 455fd0fd | FACT |
| E20 | Kernel feed detail carries `dimensions: Vec<(u32, VId)>` | external_subledger.rs:46–52 @ 455fd0fd | FACT |
| E21 | CLI feed rows admit only source_digest, account, side, amount, entity, party | crates/fa-cli/src/external_subledger.rs:104–115 @ 455fd0fd | FACT |
| E22 | CLI refuses other fields with "unsupported field" | fa-cli/src/external_subledger.rs:60–71 @ 455fd0fd | FACT |
| E23 | Ordinary post legs accept `"dimensions": {"cost_center": …}` for the 8 kinds | README.md:2566 @ 455fd0fd | FACT |
| E24 | Feed review must be `Reviewed` by a principal ≠ document.retrieved_by | external_subledger.rs:354–362 @ 455fd0fd | FACT |
| E25 | Feed summary must equal the complete gross detail fold by account, unit, side, dimensions | external_subledger.rs:341–345 @ 455fd0fd | FACT |
| E26 | fa consolidate posts nothing; cross-book, CTA and posted elims stay with fa-76hy | crates/fa/src/consolidation.rs:1–20 @ 455fd0fd | FACT |
| E27 | Unrealized profit in inventory not eliminated | consolidation.rs:206 @ 455fd0fd | FACT |
| E28 | Goodwill and pre-acquisition RE not modeled | consolidation.rs:209 @ 455fd0fd | FACT |
| E29 | Multi-parent ownership refused | consolidation.rs:366 @ 455fd0fd | FACT |
| E30 | Book-to-book reason codes are a closed enum of nine | crates/fa-statements/src/concordat.rs:45–64 @ 455fd0fd | FACT |
| E31 | Nine rounding laws registered; no TaxAuthority regime law | registries/rounding_laws.toml:12–52 @ 455fd0fd | FACT |
| E32 | TaxAuthority exists only as an IssuedTo audience | crates/fa-journal/src/issuance.rs:80–87 @ 455fd0fd | FACT |
| E33 | Six allocation laws registered | registries/allocation_laws.toml:8–63 @ 455fd0fd | FACT |
| E34 | LIFO admitted for US-GAAP and US-TAX only; refused under IFRS citing IAS 2.25 | registries/lot_laws.toml:25–33 @ 455fd0fd | FACT |
| E35 | Asset schedules are straight-line, ≤1,200 periods, kinds Depreciation and Amortization | crates/fa-model/src/asset_cost.rs:1,18,23–25 @ 455fd0fd | FACT |
| E36 | Asset-schedule terms cannot be amended | crates/fa/src/asset_cost.rs:82 @ 455fd0fd | FACT |
| E37 | No depletion code in FA crates or registries | `git grep -i depletion` @ 455fd0fd | FACT |
| E38 | max_close_run_tasks = 16 | registries/limits.toml:200–201 @ 455fd0fd | FACT |
| E39 | 71 Lantern procedures incl. aging.inventory and expense.capitalization | registries/procedures.toml @ 455fd0fd | FACT |
| E40 | 75 invariant clauses live, 8 dormant | registries/invariants.toml @ 455fd0fd | FACT |
| E41 | 22 document kinds; 5 provenance grades | registries/evidence_policy.toml:42–137 @ 455fd0fd | FACT |
| E42 | Exit codes 0, 2–8; 1 never emitted | plan:2862; registries/exit_codes.toml @ 455fd0fd | FACT |
| E43 | Dry runs consume no idempotency key | README.md:1793 @ 455fd0fd | FACT |
| E44 | File I/O confined to caller's working directory or daemon file root | README.md:1935–1936 @ 455fd0fd | FACT |
| E45 | Invoice lines carry declared tax_amount/tax_account; no rate inferred | README.md:519–524 @ 455fd0fd | FACT |
| E46 | Fixture approvals are "same-harness fixture roles, not independent human audits" | README.md:748 @ 455fd0fd | FACT |
| E47 | Bundles are deterministic; producer and time in detached ProductionReceipt | plan:871 @ 455fd0fd | FACT |
| E48 | V19 SoD PARTIAL, incl. keyless `--as` bypass | plan:1583 @ 455fd0fd | FACT |
| E49 | FM: FA via fad + `fa --json` subprocess, signed outbox, identical bytes and keys | franken_mining/COMPREHENSIVE_PLAN…:4307–4315 @ f3134cb2 | FACT |
| E50 | FM: one summary per (site, flow family, month, book); truck/assay/shift posting prohibited | FM plan:4326–4335 @ f3134cb2 | FACT |
| E51 | FM key grammar `fmine1:<book>:<slot_kind>:<site>:<family|step>:<period>:g<gen>` | FM plan:4343–4344 @ f3134cb2 | FACT |
| E52 | FM writer model t(n) = 0.118 s + 1.07 ms·n; review ρ 7.5 daily vs 0.25 monthly | FM plan:4699–4713 @ f3134cb2 | FACT |
| E53 | FM 17-part pack table | FM plan:4439–4461 @ f3134cb2 | FACT |
| E54 | FD-FA-00: posture subprocess, pin git:41363acb, confined to fmine-fa-bridge | franken_mining/franken-stack.lock:31–39 @ f3134cb2 | FACT |
| E55 | No fmine-fa-bridge, fmine-metalacct or fmine-acctpack crate exists | `git ls-tree f3134cb2 crates/` | FACT |
| E56 | FM synthetic FA book folds with SHA-256 | crates/fmine-gen/src/fa_book.rs:7,161 @ f3134cb2 | FACT |
| E57 | FF ADR-ACCT-10: fresh working dir per fa call; Unknown reconciled by key | franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:5081–5091 (working tree 2026-11-28) | FACT |
| E58 | FF ADR-FA-05: bridge checks FA revision, binary and exit-table digests every call | FF plan:8224–8229 (working tree 2026-11-28) | FACT |
| E59 | §613(b)(6)(A): 5% for gravel, sand, stone (except stone in (7)) | law.cornell.edu/uscode/text/26/613 (fetched 2026-11-28) | FACT |
| E60 | §613(b)(7): 5% when used as rip rap, ballast, road material, rubble, concrete aggregates, unless sold on bid vs a (3) mineral | same | FACT |
| E61 | §613(a): allowance ≤ 50% of taxable income from the property, computed without depletion and §199A | same | FACT |
| E62 | §613(b)(7) lists limestone, dolomite, granite, calcium carbonates at 14% | same (agent) | FACT† |
| E63 | Purchased transportation to customer reduces delivered price for gross income from mining | ecfr 26 CFR 1.613-4(e)(2) | FACT† |
| E64 | Hauling to customers is nonmining transportation | 26 CFR 1.613-4(d)(3)(i) | FACT† |
| E65 | Proportionate profits: (mining costs ÷ total costs) × gross sales | 26 CFR 1.613-4(d)(4) | FACT† |
| E66 | §291(a)(2) 20% cutback applies only to iron ore and coal | law.cornell.edu/uscode/text/26/291 | FACT† |
| E67 | 100% bonus permanent for property acquired after 2025-01-19 | 26 USC 168(k); IRS Notice 2026-11 | FACT† |
| E68 | 2026 §179 limit $2,560,000, phase-out above $4,090,000 | Rev. Proc. 2025-32 §4.24 | FACT† |
| E69 | 2026 §448(c) gross-receipts threshold $32,000,000 | Rev. Proc. 2025-32 §4.30 | FACT† |
| E70 | §168(n): "production" excludes activities other than agricultural and chemical production | 26 USC 168(n)(2)(E) | FACT† |
| E71 | Vulcan: freight "accounted for as a fulfillment activity"; costs in cost of revenues | VMC FY2025 10-K Note 2 (vmc10k.txt:2888) | FACT |
| E72 | Vulcan consolidated freight & delivery revenues $1,008.3M (2025) | VMC 10-K (vmc10k.txt:2897) | FACT |
| E73 | Vulcan aggregates freight-adjusted revenues $4,985.4M; $21.98/t on 226.8M t | VMC 10-K Item 7 (vmc10k.txt:1670–1680) | FACT |
| E74 | Vulcan segment freight $1,215.2M includes intersegment and remote-site freight eliminated in consolidation | vmc10k.txt:1674–1680 | FACT |
| E75 | Vulcan cash GP $2,568.3M; reported $11.33/t | vmc10k.txt:1690–1705 | FACT |
| E76 | Rounded-input 2,568.3/226.8 = $11.32; consistent tons interval (226.764, 226.781] Mt | computed from E78/E80 (KAT-AGG-14) | FACT |
| E77 | ~80% of Vulcan aggregates shipments go by truck from producing location to customer | vmc10k.txt:532 | FACT |
| E78 | Martin Marietta elected delivery as fulfillment activity, principal, gross | MLM FY2025 10-K Note A (mlm10k.txt:8417) | FACT |
| E79 | Knife River ASP includes freight and delivery and other revenues | KNF 10-K (knf10k.txt:1003); KNF 8-K | FACT |
| E80 | CRH haulage costs are in SG&A | CRH FY2025 10-K MD&A | FACT† |
| E81 | Vulcan uses LIFO for most inventories; reserve $407.8M | vmc10k.txt:2564,2947 | FACT |
| E82 | Martin Marietta reserves finished goods in excess of one year's sales (2-yr avg) | mlm10k.txt:8508 | FACT |
| E83 | Vulcan production-phase stripping inventoried; pre-production capitalized, unit-of-sales | vmc10k.txt:2675–2676 | FACT |
| E84 | Vulcan depletion: unit-of-sales on estimated recoverable units | vmc10k.txt:2589 | FACT |
| E85 | Vulcan: "Mineral leases are exempt from balance sheet recognition" | vmc10k.txt:2584 | FACT |
| E86 | Martin Marietta royalties "prescriptively excluded from the scope of ASC 842"; expense $104M | mlm10k.txt:15766 | FACT |
| E87 | Vulcan aggregates intersegment sales $497.1M at local market prices | vmc10k.txt:2846,3984 | FACT |
| E88 | Knife River: ~35% of 2025 aggregates used internally | knf10k.txt:401 | FACT |
| E89 | Vulcan tax benefit of depletion $(43.1)M, (3.1)% | vmc10k.txt:3258 | FACT |
| E90 | Vulcan VPP: unit-of-sales recognition; purchaser's share excluded from revenue | vmc10k.txt:2904–2910 | FACT |
| E91 | Vulcan PPA: goodwill primarily represents DTLs from carryover basis | VMC 10-K Note 19 | FACT† |
| E92 | S-K 1302(e)(4): QP price current as of fiscal year-end; no trailing average mandated | law.cornell.edu/cfr/text/17/229.1302 | FACT |
| E93 | S-K 1303: summary for ≥2 properties incl. 3-year aggregate production | law.cornell.edu/cfr/text/17/229.1303 | FACT |
| E94 | MN §298.75: county option, 21.5¢/yd³ or 15¢/t excavated, quarterly | revisor.mn.gov/statutes/cite/298.75 | FACT |
| E95 | OH 5749.02: 2¢/t sand and gravel and limestone or dolomite; eff. 2025-09-30 | codes.ohio.gov/ohio-revised-code/section-5749.02 | FACT |
| E96 | TX: seller-billed delivery charges taxable even if separately stated | 34 TAC §3.303(a) (Cornell LII) | FACT |
| E97 | CA: separately stated post-sale carrier charges excluded up to cost | CDTFA Reg. 1628(a),(b)(2) | FACT |
| E98 | ASC 930-330-25-1: production-phase stripping is an inventory cost | FASB ASC (not retrieved) | FACT[U] |
| E99 | ASC 842-10-15-1 excludes leases to explore for or use minerals | FASB ASC (not retrieved) | FACT[U] |
| E100 | Mineral-pack known answers KAT-AGG-01…15 computed exactly | scratchpad kat.py run 2026-11-28 | FACT |
