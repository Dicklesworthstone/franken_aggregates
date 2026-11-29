# R5 — cc_1 on P6A (§§35–37, 39) and P6B (§38, Appendices E–F)

Round 5, reviewer pane `cc_1`. Read: PLAN_SPINE v0.4, ADJ (all; §13 in full), MO-PLAN-WRITE, MO-R5-NOTE, P6A and P6B
in full, P8 §45.3/§46.2/§47, the P6A/P6B rows of EXT1_ASSIGN, the "E1 seams" rows of SEAMS_OPEN, the I5_lead "E1
seam pass", and the E1 items I11, B01 and B14 in EXT1_deep_review. Cross-part greps covered P2, P3A, P3C, P4, P5,
P7, PG, PH and GEN_registers; MOR_CASE rows E665–E666, E772–E773, E830–E832, E848, E883 and E907 and MOR claim
C144 were read for the evidence. Sibling repos were read with `git show` / `git cat-file` / `git merge-base` only.
Arithmetic was recomputed with `python3 -I`, and every `-` and context line in the diffs below was checked
verbatim against the current part files.

Steady-state verdict: both parts are close to converged. The E1 rulings assigned to them are implemented as typed
contracts, invariants, guards, refusals and staged gates, and every new fixture I recomputed is exact. Three findings
are major. KAT-AGG-19 runs in no stage at the actual FA pin. One applied seam row did not land in P6B: refusals 460
and 462 are absent. P6B's SEC mirror row expects Exhibit 96 filings that the plan's own evidence says do not exist.
The other six findings are minor. None is structural.

## 1. Summary table

| Change | Part:§ | Kind | Severity | One line |
|---|---|---|---|---|
| R5-cc_1-01 | P6A:§39.7 (+P7 §40.1, P8 §45.3/§47) | seam / implementability | major | KAT-AGG-19 has no runnable stage at `455fd0fd`; split it into a local roster half (runs now) and a native half (`Ineligible` until a manifest pin), with exact-cent fixtures |
| R5-cc_1-02 | P6B:§38.5–38.6, §38.9, F.4 | seam | major | The applied seam row asked for FQUARRY-REF-460/462, but P6B maps TwinCalibration and DealCleanRoom breaches to 252/701, which is a second code for each breach |
| R5-cc_1-03 | P6B:§38.1, §38.8, E.2 (+P4 §28.4) | correctness / value | major | VMC, MLM, CRH and Amrize file no Exhibit 96 and claim no material property (E772–E773, E830–E832). The observation is the §229.1303 summary at division support, and absence must be a typed record |
| R5-cc_1-04 | P6B:§38.4, §38.9 (+P4 §29.5) | implementability / seam | minor | KA-AGG-33 lacks exact arithmetic and has no `SharedSamplingUnit` or `SharedMeasurementError` control; P4 spells a variant `SharedSamplingOrReportingUnit` |
| R5-cc_1-05 | P6B:§38.4, §38.9 | correctness | minor | Statutory floors (`≥ 3` CA operations, TOARC 3/2) and a `check_joint_differencing: bool` are record fields, so data can weaken a statute |
| R5-cc_1-06 | P6A:§35.5–35.6 (+P5 §34) | seam / ergonomics | minor | A rider failure on a local model route has two codes (535 and 269); ADJ-P-9 names 269, and its remedy is the one that helps |
| R5-cc_1-07 | P6A:§36.7 (+P8 §45.3) | implementability | minor | The GATE-SCOPE-01 control suite says "all 10 negatives" but lists 12; the denominator must be exact for GATE-VERIFY-01 |
| R5-cc_1-08 | P6A:§37.7 (+P8 §45.3) | seam | minor | The GATE-MATDB-01 date-moving failure classes differ between the home text ("licence, custody or integrity") and P8 ("licence or confidentiality") |
| R5-cc_1-09 | P6A:§35.1, §39.7 (+PH H.1) | editorial / seam | minor | Two sentences were broken by an earlier substitution; H.1 points `registries/lifts.toml` at §36, but its home is §37.4 |

## 2. Changes

### R5-cc_1-01 — KAT-AGG-19: split into a local roster half that runs at the pin and a native half that waits

**Analysis.** ADJ-E1-36 (E1 B14) has five acceptance controls: missing and unexpected balanced child batches are
found even when net totals agree; an empty roster needs a supported zero-population declaration; changed child
bytes fail; and source truth stays separate from FA manifest equality. The text disagrees about when these run:

- P6A §39.7 runs them "Under the qualified FA pin exposing native `manifest.rs` (or the local manifest evaluator
  while `455fd0fd` lacks `manifest.rs`)".
- P6A's own M1 paragraph ("when evaluated on a manifest-capable pin"), P7 §40.1 lines 22–24 ("only once a
  manifest-capable pin is admitted") and both P8 GATE-FA-01 rows (M0 BD-016 "once a manifest-capable pin is
  admitted", M1 BD-042 "on a manifest-capable pin") run them only on a manifest-capable pin.

I checked the premises read-only:

- `455fd0fd` has no `external_subledger/manifest.rs`.
- `f32c64a6` has it. Its caps are 4,096 children, 4,096 total cells, 1 MiB manifest and 8 MiB report
  (`crates/fa-journal/src/external_subledger/manifest.rs:36–39`, cited below as `manifest.rs`), and `f32c64a6`
  is on `origin/main`.
- `git merge-base --is-ancestor` fails in both directions, so the two histories diverge.

OPEN-PROG-3's default is to archive `455fd0fd`, and no work package re-pins FA. Four consequences follow:

1. On the default path the B14 acceptance controls run in no stage.
2. "The local manifest evaluator" is the parallel outer protocol that ADR-ACCT-25 says not to build before the
   native manifest has been evaluated.
3. An exit row whose content depends on an unscheduled re-pin cannot be checked. GATE-VERIFY-01 cannot tell
   whether a missing KAT-AGG-19 receipt is a pass, a miss or out of scope.
4. A re-pin to the `f32c64a6` line invalidates the KAT-AGG-16 measurements taken at `455fd0fd`, and the text does
   not say so.

ADR-ACCT-25 already places the completeness proof in the domain: `FaPopulationManifestEval.expected_roster`
(`ExpectedSourceRosterRef`, the type §24.4 uses for field coverage), §25's `CloseCell.expected_effects` and the
G-ACCT-4 slot roster. Those controls can run at the pin today. Only the FA-native comparison needs the re-pin.

The fixture below adds a compensating-swap case in which net and gross totals both agree. A totals-only check, and
therefore FA balance or fold parity, cannot see that case; only the key roster and child commitments catch it. FA's
own verification already behaves this way at `f32c64a6`: `Mismatch` on a digest mismatch, `Incomplete` on missing or
unexpected children, and an empty manifest needs zero rows and no totals (`manifest.rs:143–145,416–419`). Arithmetic
(`python3 -I`): 125,000 + 40,000 + 7,500 = 172,500. Dropping C3 gives 165,000; adding C4 of 6,000 gives 178,500;
swapping C3 for a C4 of 7,500 gives 172,500 with the key sets differing in {C3, C4}.

**Rationale.** Under the default pin path this makes the B14 acceptance executable now, at no extra cost. It also
gives each exit row a fixed scope and records the cost of a re-pin. *Why:* a population check counts only when it
runs against the pin that is actually admitted.

```diff
--- a/planning/plan_parts/P6A.md
+++ b/planning/plan_parts/P6A.md
@@ §39.7 KAT-AGG-19
-**KAT-AGG-19 (FA population manifest controls; `ADR-ACCT-25`, ADJ-E1-36).** Under the qualified FA pin exposing
-native `external_subledger/manifest.rs` (or the local manifest evaluator while `455fd0fd` lacks `manifest.rs`),
-exercise five mandatory controls: (1) a missing balanced child batch is detected even when net totals agree; (2) an
-unexpected balanced child batch is detected even when net totals agree; (3) an empty roster requires an explicit
-supported zero-population declaration; (4) changed child bytes fail the expected commitment (`FQUARRY-REF-507`,
-exit 8); and (5) source-system truth and coverage remain a separate verdict from FA manifest equality, with zero
-adoption credit from README or source inspection alone.
+**KAT-AGG-19 (FA population controls; `ADR-ACCT-25`, ADJ-E1-36).** Two halves with separate verdicts. Fixture in
+exact cents, every child balanced: expected children `C1` 125,000, `C2` 40,000 and `C3` 7,500 (gross debits = gross
+credits = 172,500; net 0). Controls: (1) deliver `C1` and `C2`: net 0 agrees, gross 165,000 ≠ 172,500 and key `C3`
+is missing; (2) add an unexpected `C4` of 6,000: gross 178,500 and key `C4` is extra; (3) drop `C3` and add `C4` of
+7,500: net and gross both equal 172,500, so only the key roster and child commitments detect it; (4) an empty roster
+without an explicit supported zero-population declaration refuses (`FQUARRY-REF-507`, exit 8); (5) changed child
+bytes fail the expected commitment (`FQUARRY-REF-507`, exit 8); (6) source-system truth and coverage stay a separate
+verdict from any manifest equality. The *local roster half* runs (1)–(4) and (6) at `455fd0fd` against
+`FaPopulationManifestEval.expected_roster`, §25's `CloseCell.expected_effects` and the slot roster under G-ACCT-4
+(M0 `BD-016`, M1 `BD-042`). It is the domain-owned completeness proof, not a parallel FA manifest
+(ADR-ACCT-25). The *native half* runs (1)–(5) against FA's `ExternalFeedManifest`
+verification (`Incomplete` on missing or unexpected children, `Mismatch` on a changed detail commitment; an empty
+manifest needs zero rows and no total cells; `fa-journal/…/manifest.rs:143–145,416–419@f32c64a6`,
+`CheckedAtPinnedSource`), and
+only after `OPEN-PROG-3` admits a manifest-capable pin. `f32c64a6` and `455fd0fd` are on diverged histories (neither
+is an ancestor of the other), so that admission reruns the full KAT-AGG-16 roster at the new pin. Until then the
+native half is `Ineligible`, its §39.8 state stays `SourceObserved`, and README or source reads earn zero credit.
@@ §39.7 M1 paragraph
 target/build, including positive balanced summary with dimensions, deliberately wrong trial-balance receipt,
-`KAT-AGG-19` manifest controls when evaluated on a manifest-capable pin, and the `max_close_run_tasks = 16`
+`KAT-AGG-19`'s local roster half (its native half only on an admitted manifest-capable pin), and the
+`max_close_run_tasks = 16`
 registry limit (E433). Observe 16 tasks in a bounded close fixture and a defined refusal for 17, or keep a larger
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ §45.3 (M0 GATE-FA-01; M1 GATE-FA-01)
-| M0 | GATE-FA-01 | pin battery: KAT-AGG-16 positive and negatives at `455fd0fd`, incl. the wrong-branch `TRUNK` negative; KAT-AGG-19 manifest controls once a manifest-capable pin is admitted | exit | WP-10 | BD-016 | narrow: KILL-FA-BRIDGE (`NotBookedInFA` workpapers) |
+| M0 | GATE-FA-01 | pin battery: KAT-AGG-16 positive and negatives at `455fd0fd`, incl. the wrong-branch `TRUNK` negative; KAT-AGG-19 local roster half (controls 1–4 and 6, incl. the equal-gross swap) at `455fd0fd`; its native half `Ineligible` until a manifest-capable pin is admitted, which reruns KAT-AGG-16 at that pin | exit | WP-10 | BD-016 | narrow: KILL-FA-BRIDGE (`NotBookedInFA` workpapers) |
-| M1 | GATE-FA-01 | normal runtime command: abort, restart, recovery, wrong-branch `TRUNK` negative; held fold sample exact to the cent; KAT-AGG-19 manifest controls on a manifest-capable pin | exit | WP-18 | BD-042 | narrow: withhold failed FA routes and keep independently proved `NotBookedInFA` scope; hold fold promotion without exact-cent parity |
+| M1 | GATE-FA-01 | normal runtime command: abort, restart, recovery, wrong-branch `TRUNK` negative; held fold sample exact to the cent; KAT-AGG-19 local roster half on the runtime path (native half only on an admitted manifest-capable pin) | exit | WP-18 | BD-042 | narrow: withhold failed FA routes and keep independently proved `NotBookedInFA` scope; hold fold promotion without exact-cent parity |
@@ §47
-| BD-016 | FA pin fixtures | BD-015 | the §39.7 pin roster passes or §45.3 records the failed pin and independently qualified workpaper scope |
+| BD-016 | FA pin fixtures | BD-015 | the §39.7 pin roster, incl. the KAT-AGG-19 local roster half, passes or §45.3 records the failed pin and independently qualified workpaper scope; the KAT-AGG-19 native half is recorded `Ineligible` at `455fd0fd` |
-| BD-042 | Native FA spike and pure-Rust fold | BD-005, BD-016, BD-011 | GATE-FA-01 restart and recovery, GATE-VERIFY-03 M1 pin, and exact-cent held fold parity; for withheld paths record the §45.3 scoped workpaper proof and whether fold promotion remains held |
+| BD-042 | Native FA spike and pure-Rust fold | BD-005, BD-016, BD-011 | GATE-FA-01 restart and recovery, KAT-AGG-19 local roster half on the runtime command, GATE-VERIFY-03 M1 pin, and exact-cent held fold parity; for withheld paths record the §45.3 scoped workpaper proof and whether fold promotion remains held |
--- a/planning/plan_parts/P7_lead.md
+++ b/planning/plan_parts/P7_lead.md
@@ §40.1
   `f32c64a610fc1a3ab19f950d4f98057927ee29f9` is on `origin/main` but does not descend from the pin, so KAT-AGG-19's
-  manifest controls apply only once a manifest-capable pin is admitted (§39.7). An external
+  native manifest half applies only once a manifest-capable pin is admitted; its local roster half runs at the pin
+  (§39.7). An external
```

### R5-cc_1-02 — P6B: name FQUARRY-REF-460 and -462 for compartment escapes (applied seam row did not land)

**Analysis.** The third P6B row under "E1 seams" in SEAMS_OPEN reads "`ConfidentialityPredicateSet` covers
`TwinCalibration` restricted derivatives (FQUARRY-REF-460) and `DealCleanRoom` (FQUARRY-REF-462) …" and is marked
`done (IE1_agy_2)`. The row targets §38.4, §38.7 and F.3. P6B never mentions either code: grep finds 460 only in
P01, P3C, P8 and GEN_registers, and 462 only in P3B, P3C and GEN_registers.
Instead:

- F.4 maps "Competition wall, `DealCleanRoom` & `TwinCalibration`" to `FQUARRY-REF-701` and `252`.
- GATE-DATA-01's clean-room and tenant-compartment controls say "refuse" without a code.

The owners use other codes for the same breaches:

- P3C §24.6 and GATE-FIELD-01 require `FQUARRY-REF-460` for "identical calibration or export requests targeting
  another tenant, a public recipient or a public analog generator".
- P01 §6 says the same.
- P3C §26.6 and P3B §21.5 use `FQUARRY-REF-462` for a disabled, expired or out-of-scope clean room.

So one breach reaches the agent under two codes with two remedies, depending on whether `fquarry data export` or
`fquarry field …` caught it. GATE-DATA-01 and GATE-FIELD-01 would also assert different codes for the same
request. `252` is wrong in any case: it means "confidentiality floor or joint-release differencing fails".

The same row also asks for propagation through cancelled inputs and tombstone metadata. P6B covers only
KILL-DATA-LIC's "quarantine and tombstone the source record". One sentence in INV-DATA-2 binds the rule to P2
§13.4's `RetentionTombstone`.

**Rationale.** Each breach gets one code. The code belongs to the domain that owns the predicate, the data lane
enforces it jointly (as it already does for 701), and the two gates assert the same refusal. *Why:* an agent's
recovery depends on the code, so two codes for one breach send it down two remedies.

```diff
--- a/planning/plan_parts/P6B.md
+++ b/planning/plan_parts/P6B.md
@@ §38.5 INV-DATA-2
 - **INV-DATA-2 (Joint-release differencing, PII silence & clean-room isolation).** Every applicable predicate in
   `ConfidentialityPredicateSet` holds across single exports, joint/nested releases, complementary totals, and
   sequential snapshots (`ADJ-X2-5`, `ADJ-E1-17`, `P04-C08`); residual PII scans confirm zero surviving contact or
   owner tokens, and any admitted `DealCleanRoom` (`§26.4`, disabled until `OPEN-CAP-4`) stays isolated from
-  operational pricing, training and public exports (`G-DATA-CONF`, `ADJ-E1-24`).
+  operational pricing, training and public exports (`FQUARRY-REF-462`); a `TwinCalibration` derivative never
+  reaches another tenant, a public recipient or a public generator (`FQUARRY-REF-460`). A cancelled, withdrawn or
+  expired input keeps its predicates on every derivative until an authorized retirement records a P2 §13.4
+  `RetentionTombstone`; retirement removes payload, never a predicate (`G-DATA-CONF`, `ADJ-E1-22/24`).
@@ §38.5 guard table
-| `G-DATA-CONF` | `< 3`-operation CA disclosure, complementary-total differencing recovery, TOARC `< 3`/`< 2` breach, residual PII, or non-public competitor provenance | Refuse `FQUARRY-REF-252`, `265`, `701` (§21) (exit 7) |
+| `G-DATA-CONF` | `< 3`-operation CA disclosure, complementary-total differencing recovery, TOARC `< 3`/`< 2` breach, residual PII, non-public competitor provenance, or a `TwinCalibration` or `DealCleanRoom` compartment escape | Refuse `FQUARRY-REF-252`, `265`, `701` (§21), `460` (§24.6), `462` (§26.6) (exit 7) |
@@ §38.6
-Data-lane block `250–299` (`PLAN_SPINE` §S10, `ADJ-P-11`); `FQUARRY-REF-701` is owned by §21 and enforced jointly
-by `G-DATA-CONF`. Every `fix_cmd` is executable by the caller's role; admin steps emit `requires_input` naming
-`fquarry-mirror` or the licensor. Bind recovery arguments to the authorized request. If context or access is
+Data-lane block `250–299` (`PLAN_SPINE` §S10, `ADJ-P-11`); `FQUARRY-REF-701` (§21), `FQUARRY-REF-460` (§24.6) and
+`FQUARRY-REF-462` (§26.6) are owned elsewhere and enforced jointly by `G-DATA-CONF`; a compartment escape returns its
+owner's code, never `252`. Every `fix_cmd` is executable by the caller's role; admin steps emit `requires_input`
+naming `fquarry-mirror` or the licensor. Bind recovery arguments to the authorized request. If context or access is
@@ §38.6 refusal table
 | `FQUARRY-REF-701` | 7 | Upstream or derived competitor-private signal. |
+| `FQUARRY-REF-460` | 7 | `TwinCalibration` derivative bound for another tenant, a public recipient or generator (§24.6). |
+| `FQUARRY-REF-462` | 7 | `DealCleanRoom` disabled or expired, or recipient outside clean-room scope (§26.6). |
@@ §38.6 scoped recovery commands
 - FQUARRY-REF-701
   `fquarry market fence-audit --lineage ID --show-provenance`
+- FQUARRY-REF-460
+  `fquarry robot-docs refusal FQUARRY-REF-460`
+- FQUARRY-REF-462
+  `fquarry robot-docs refusal FQUARRY-REF-462`
@@ §38.9 GATE-DATA-01 controls
 the `ADJ-E1-24` clean-room controls (`DealCleanRoom` disabled until `OPEN-CAP-4`; with an admitted target fixture,
 clean-room reviewer valuation succeeds while commercial pricing, training and public exports receive denied
-projections, withdrawn transactions revoke access, and an own invoice with a competing counterparty passes as an
+projections (`FQUARRY-REF-462`), withdrawn transactions revoke access, and an own invoice with a competing
+counterparty passes as an
 own transaction fact) and the `ADJ-E1-22` tenant-compartment controls (`TwinCalibration` succeeds inside its
 granted tenant compartment while identical requests for another tenant, a public recipient or a public generator
-refuse). Race two individually admissible drafts whose combined release is forbidden and require at most one
+refuse with `FQUARRY-REF-460`, the code §24's GATE-FIELD-01 asserts). Race two individually admissible drafts whose
+combined release is forbidden and require at most one
@@ F.4
-| Competition wall (`INV-P8`), `DealCleanRoom` & `TwinCalibration` | `G-DATA-CONF`, `Fence` (§21) | `FQUARRY-REF-701` (7), `252` (7) | `GATE-DATA-01`, §21, §24, §26: rival private quote refuses (`701`); `DealCleanRoom` disabled until `OPEN-CAP-4` and blocks pricing/training/public exports while own-invoice passes (`ADJ-E1-24`); `TwinCalibration` blocks cross-tenant/public reuse (`ADJ-E1-22`) | Every run |
+| Competition wall (`INV-P8`), `DealCleanRoom` & `TwinCalibration` | `G-DATA-CONF`, `Fence` (§21) | `FQUARRY-REF-701` (7), `460` (7), `462` (7) | `GATE-DATA-01`, §21, §24, §26: rival private quote refuses (`701`); `DealCleanRoom` disabled until `OPEN-CAP-4` and blocks pricing/training/public exports (`462`) while own-invoice passes (`ADJ-E1-24`); `TwinCalibration` blocks cross-tenant/public reuse (`460`, `ADJ-E1-22`) | Every run |
```

### R5-cc_1-03 — SEC property disclosures: the large aggregates issuers file summaries, not Item 1304 or Exhibit 96

**Analysis.** P6B §38.1 says selected Item 1304 disclosures "and Exhibit 96 technical reports supply narrower
property-support observations". The §38.8 Week-1 mirror row `sec.edgar_agg` schedules "S-K 1304 property tables &
Ex.96 (`VMC,MLM,CRH,KNF,EXP,AMRZ`)", and App. E.2 lists the same with ACA, SUM, USLM and TTAM. The plan's own
evidence says these issuers have neither:

- E772 (Vulcan FY25 10-K): no Exhibit 96; "no individual mining property is individually material"; reserves by
  7 divisions.
- E773 (Martin Marietta FY25 10-K): no Exhibit 96; reserves by 4 divisions.
- E830 (CRH): "None of CRH's mineral-bearing properties are individually material."
- E831 (Amrize): none of its sites is "deemed individually material". Eagle reports reserves by named location.
- E832: among the companies checked, only USLM (Exhibits 96.1–96.4, lime) and Titan America (F-1 Exhibits 96.1
  Pennsuco and 96.2 Roanoke) filed Exhibit 96. EDGAR full-text search for "technical report summary" returns zero
  hits for VMC, MLM, KNF, CRH, EXP, ACA, SUM and Amrize for 2019–2026.

All five rows are DIGEST-EXT in MOR_CASE. E665 is VERIFIED: §229.1303(b)(3)(i) allows summary tables by state or
group of states. E1 B01 itself warns that "SEC correspondence explicitly distinguishes aggregate summary production
from material individual-property disclosure".

This has three consequences:

1. The Week-1 capture would be built around exhibits that do not exist for six of the named issuers.
2. A correct "not individually material" filing would look like a capture failure (`Unavailable`), not like the
   selection evidence ADJ-E1-23 asks the plan to model.
3. The ruling asks for the class "with its selection". P4's `IssuerPropertyDisclosure` has a `selection_scope:
   PropertySelectionScope` field, but no part defines `PropertySelectionScope`, and a record keyed by `property:
   SiteId` cannot exist for an issuer that names no material property. So the most common filing in this industry,
   "no individual property is material", has no typed home. A §229.1303 division table can already be stored as
   a P4 `Observation` at its own `Support`, but nothing ties it to the filing's selection statement, and INV-P10
   forbids pushing it down to a site. Separately, §38.4's `DataSourceRecord.observation_class:
   SourceObservationClass` names an enum that no part defines.

This change does not challenge ADJ-E1-23. `IssuerPropertyDisclosure` stays at property support (Titan America's
Pennsuco and Roanoke reports are the live cases). The change adds the ruling's selection as its own issuer-level
record, so a "none individually material" statement is evidence about selection rather than a missing file.

**Rationale.** The mirror then captures what exists and records an absence as a typed absence. The twin can use
division-level reserve tables without promoting them to sites. *Why:* the most informative property-level SEC
observation in this industry is usually a summary table, and the plan should register what was actually filed.

```diff
--- a/planning/plan_parts/P6B.md
+++ b/planning/plan_parts/P6B.md
@@ §38.1 first base-rate bullet
   vintage and independent verification are modeled explicitly without expanding coverage to undisclosed sites or
-  equating reported production to effective capacity. MSHA active/intermittent aggregates IDs total 4,334 Stone
+  equating reported production to effective capacity. For the largest aggregates issuers that observation is mostly
+  absent: Vulcan, Martin Marietta, CRH and Amrize state that no individual property is material and file no Exhibit
+  96 (E772–E773, E830–E831); among the companies checked only Titan America (Pennsuco, Roanoke) and USLM (lime)
+  filed Exhibit 96 (E832; all DIGEST-EXT). Their reserves appear in §229.1303 summary tables by division or state
+  group (E665–E666), which enter at that summary support, never at a site. A "not individually material" statement
+  is selection evidence stored as a typed absence, never a capture failure. MSHA active/intermittent aggregates IDs
+  total 4,334 Stone
@@ §38.8 Week-1 mirror table
-| `sec.edgar_agg` | EDGAR bulk `companyfacts.zip`/`submissions.zip` + targeted 10-K/Q/Ex.95 + S-K 1304 property tables & Ex.96 (`VMC,MLM,CRH,KNF,EXP,AMRZ`) | `Live` | `T3` | Shared `≤ 10 req/s` token bucket + declared `User-Agent`; freeze metric basis & property support (`IssuerPropertyDisclosure`, `17 CFR §229.1304`, `ADJ-E1-23`, `E018`, `P04-C06/C09`, E772–E782) |
+| `sec.edgar_agg` | EDGAR bulk `companyfacts.zip`/`submissions.zip` + targeted 10-K/Q/Ex.95 + §229.1303 summary reserve tables (`VMC,MLM,CRH,KNF,EXP,AMRZ`) + Item 1304 / Ex.96 where filed (Titan America Pennsuco, Roanoke; E832) | `Live` | `T3` | Shared `≤ 10 req/s` token bucket + declared `User-Agent`; freeze metric basis and disclosure support (division/state-group summary vs property; `IssuerPropertyDisclosure`, `17 CFR §§229.1303–1304`, `ADJ-E1-23`, `E018`, E665–E666, E772–E782, E830–E832, `P04-C06/C09`); a missing Ex.96 under a "not individually material" statement is a typed absence, never `Unavailable` |
@@ App. E.2 SEC row
-| SEC EDGAR APIs & Filings (`sec.edgar`) | `https://www.sec.gov/search-filings/edgar-application-programming-interfaces` (`https://efts.sec.gov/LATEST/search-index`; rule `https://www.ecfr.gov/current/title-17/section-229.1304`) | SEC / private filers | Issuer 10-K/10-Q/8-K/Ex.95 and Item 1304 property tables/Ex.96 technical reports (`IssuerPropertyDisclosure`, §28.4; `≤10 req/s` + User-Agent; VMC/MLM/CRH/KNF/EXP/AMRZ/ACA/SUM/USLM/TTAM) | Nightly bulk / continuous · `Live` | `T3` (filer copyright, `P04-C06`) | `E018`, `E197`–`E198`, `E772`–`E782`, `E829`–`E832`, `E1018`–`E1020`, `E775` (CORR), `ADJ-E1-23` |
+| SEC EDGAR APIs & Filings (`sec.edgar`) | `https://www.sec.gov/search-filings/edgar-application-programming-interfaces` (`https://efts.sec.gov/LATEST/search-index`; rule `https://www.ecfr.gov/current/title-17/section-229.1304`) | SEC / private filers | Issuer 10-K/10-Q/8-K/Ex.95, §229.1303 summary reserve tables by division or state group, and Item 1304 property tables/Ex.96 where filed (TTAM, USLM; E832) (`IssuerPropertyDisclosure`, §28.4; `≤10 req/s` + User-Agent; VMC/MLM/CRH/KNF/EXP/AMRZ/ACA/SUM/USLM/TTAM) | Nightly bulk / continuous · `Live` | `T3` (filer copyright, `P04-C06`) | `E018`, `E197`–`E198`, `E772`–`E782`, `E829`–`E832`, `E665`–`E666`, `E1018`–`E1020`, `E775` (CORR), `ADJ-E1-23` |
@@ §38.4 DataSourceRecord (define the referenced enum after the struct)
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+pub enum SourceObservationClass { // ADJ-E1-23; the class never widens the source's own support
+    PublisherSeries,           // agency or state statistic at its published support
+    IssuerCompanyMetric,       // 10-K/10-Q company or segment metric at its exact basis (E018)
+    IssuerSummaryReserveTable, // §229.1303 table by division or state group (E665); never a site
+    IssuerPropertyDisclosure,  // §229.1304 property table or Ex.96 at property support (§28.4)
+    IssuerSelectionStatement,  // the filing's material-property selection, incl. "none material" (§28.4)
+    ContractMeasurand,         // DOT installed-bid items (RL-AGG-04); never an FOB price
+}
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ §28.4 (seam; P4 owner)
 enum PropertyDisclosureKind { Item1304PropertyTable, TechnicalReportSummary }
+enum PropertySelectionScope { // what the filing says it selected (E772–E773, E830–E832)
+    MaterialSubset { properties: Vec<SiteId> },
+    NoneIndividuallyMaterial { statement: RowLocator }, // typed selection evidence, never a capture failure
+}
+struct IssuerDisclosureSelection { // one per issuer filing; §229.1303 tables stay Observations at their Support
+    issuer: EntityId, filing: SourceSnapshotId, period: HalfOpenInterval,
+    scope: PropertySelectionScope, summary_tables: Vec<ObservationId>,
+}
 struct IssuerPropertyDisclosure {
@@
-    selection_scope: PropertySelectionScope, // material-property subset; never extends to undisclosed sites
+    selection: IssuerDisclosureSelectionId, // the filing's selection; never extends to undisclosed sites
@@ §28 controls (P4.md:218–220)
 and period support without expanding coverage to undisclosed sites or overwriting independently measured data;
-a withheld-property control keeps inference wider on sites lacking the disclosure; and issuer-reported production
-stays distinct from effective capacity. X6 §4.
+a withheld-property control keeps inference wider on sites lacking the disclosure; a `NoneIndividuallyMaterial`
+filing admits its §229.1303 division table only at division support and narrows no site; and issuer-reported
+production stays distinct from effective capacity. X6 §4.
```

The App. E.2 hunk changes the Grain cell and adds E665–E666 to the MOR_CASE cell. `IssuerDisclosureSelectionId`
joins the plan's single typed ID namespace (`fquarry-core::ids`, ADJ-P-4).

### R5-cc_1-04 — KA-AGG-33: exact arithmetic, controls for the two untested roles, and one variant name

**Analysis.** KA-AGG-33 is the E1-assigned known answer for ADJ-E1-21. It has three gaps.

1. **No numbers.** MO-R5-NOTE asks for "known answer with exact arithmetic". The residual case is stated only
   symbolically, so a fresh agent can build a fixture in which the two scores agree and the control shows nothing.
   The point of the case is that the full-`Y` score looks much better than the residual score because `X` is
   copied into both sides. The fixture should make that visible. Recomputed with `python3 -I`: `X = 900`,
   `Z = 100`, `Z_hat = 80` give a full-`Y` error of 20/1,000 = 2.0 % and a residual error of 20/100 = 20.0 %, a
   tenfold understatement.
2. **Two untested roles.** INV-DATA-5 says `SharedMeasurementError` and `SharedSamplingUnit` "require
   blocked/grouped inference", but no control exercises either one, although the text says "all five distinct
   lineage dispositions" while the enum has six roles. The lane already holds a real `SharedSamplingUnit` case.
   P6B ADR-DATA-05 preserves PA's Gettysburg Quarry and Gettysburg Quarry North permit rows, which repeat one
   site's `193,414 t / 9,761 h` (E907, P4 §29.4). A row-level split that puts one row in calibration and the other
   in the holdout leaks the site into the holdout. The `SharedMeasurementError` case is the scale house: two
   series computed from one scale-ticket stream carry the same calibration error, so treating them as independent
   replicates understates error.
3. **Variant name mismatch.** P4 INV-TWIN-5 spells the variant `SharedSamplingOrReportingUnit`, but the defining
   §38.4 enum, ADJ-E1-21 and the PG glossary say `SharedSamplingUnit`. P4 means "or reporting unit". Put that
   meaning in the §38.4 doc comment and use one variant name.

**Rationale.** Every `LineageRole` then has a control, the residual contract has a falsifiable number, and the enum
has one spelling across parts. *Why:* typed lineage is useful only if each type changes a verdict in a test.

```diff
--- a/planning/plan_parts/P6B.md
+++ b/planning/plan_parts/P6B.md
@@ §38.4 LineageRole
-    SharedSamplingUnit,        // triggers cluster / block grouping
+    SharedSamplingUnit,        // same site, permit, respondent or reporting unit in both splits: block grouping
@@ §38.9 KA-AGG-33
-**KA-AGG-33 (Typed measurement lineage and witnessed residual `Y = X + Z`; `ADJ-E1-21`).** Exercise all five
-distinct lineage dispositions under `INV-DATA-5` and `GATE-DATA-03`: (1) `USGS` annual/base ↔ `MSHA` hours
+**KA-AGG-33 (Typed measurement lineage and witnessed residual `Y = X + Z`; `ADJ-E1-21`).** Exercise seven
+lineage dispositions, one or more per `LineageRole`, under `INV-DATA-5` and `GATE-DATA-03`: (1) `USGS` annual/base ↔
+`MSHA` hours
@@
-(`MetadataOnly`) does not disqualify an independent physical score; and (5) for `Y = X + Z` where `X` is observed
+(`MetadataOnly`) does not disqualify an independent physical score; (5) for `Y = X + Z` where `X` is observed
 and `Z` is independently measured later, `Y_hat = X + Z_hat` refuses full-process validation of `Y` (`270`), while
 scoring the witnessed residual `Y − X = Z` against `Z_hat` succeeds under its narrower witnessed-residual contract.
-Unproved ancestry remains unproved (`270` on any promoted split).
+Fixture (synthetic; state × year; thousand source tons): `X = 900`, `Z = 100`, `Y = 1,000`, `Z_hat = 80`, so
+`Y_hat = 980`. The refused full-`Y` score shows 20/1,000 = 2.0 % error and the admitted residual score 20/100 =
+20.0 %: scoring `Y` would credit the model with the 900 it never predicted and understate its error tenfold.
+(6) `SharedSamplingUnit`: PA's Gettysburg Quarry and Gettysburg Quarry North permit rows repeat one site's
+`193,414 t / 9,761 h` (E907, ADR-DATA-05). A row-level split that puts one row in calibration and the other in the
+holdout refuses (`270`); the same split blocked on the site's `measurement_group` passes. (7)
+`SharedMeasurementError`: a synthetic state return and a tenant shipment series computed from the same
+scale-ticket stream share that scale's calibration error; scoring them as independent replicates refuses (`270`),
+and the same comparison with both in one measurement group and their covariance carried passes. Unproved ancestry
+remains unproved (`270` on any promoted split).
@@ §38.9 corpus controls
-`date moves (KILL-DATA-EROSION)`) includes an independent positive state-return split, `KA-AGG-33`'s five
+`date moves (KILL-DATA-EROSION)`) includes an independent positive state-return split, `KA-AGG-33`'s seven
 typed-lineage controls (preserving the USGS annual-base overlap negative) and an unknown quarterly ancestry
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ §29.5 INV-TWIN-5 (seam; P4 owner)
-  (`ExactArithmeticDependency`, `EstimatorInput`, `SharedMeasurementError`, `SharedSamplingOrReportingUnit`,
+  (`ExactArithmeticDependency`, `EstimatorInput`, `SharedMeasurementError`, `SharedSamplingUnit` (incl. reporting
+  unit),
@@ §29.8
 USGS/MSHA circularity negative, independent same-site belt vs truck measurements, copied two-agency reports,
-metadata-only coordinate join and witnessed `Y = X + Z` residual scoring. B6 §6.9, P02 §C04, ADJ-X6-5.
+metadata-only coordinate join, witnessed `Y = X + Z` residual scoring, the blocked split for duplicated
+same-site permit rows (`SharedSamplingUnit`) and the shared-scale pair (`SharedMeasurementError`). B6 §6.9, P02
+§C04, ADJ-X6-5.
```

The P4 §29.5 hunk adds one line, so reflow that bullet when applying it.

### R5-cc_1-05 — Statutory floors are constants of the predicate kind, not record fields

**Analysis.** `ConfidentialityPredicateKind::CaPrc2207g { min_mining_operations: u8, check_joint_differencing:
bool }` and `ToarcMunicipal { min_clients: u8, min_reporting: u8 }` carry the statutory floor and a differencing
switch as data. The floors themselves are fixed: PRC §2207(g) sets ≥ 3 mining operations (E883), and TOARC Table 2
sets ≥ 3 clients with ≥ 2 reporting (E848).

ADR-DATA-03 says narrowing "requires an explicit versioned scope/authority revision rather than switching an enum
variant". However, `revision_witness` sits on the set, not on each predicate. A registry row or decoder that builds
`CaPrc2207g { 2, false }` from the start is not a narrowing of anything, so no revision is checked. That row would
silently turn off the differencing audit that INV-DATA-2 and the `90 − 35 − 25 = 30` control rely on. The plan
already treats `NoClaimFlags` this way: a zero-sized type with no setter. A statute gets the same treatment.

**Rationale.** A different rule is a new predicate kind with its own anchor, never a smaller number in an existing
one. Strict decoding refuses a row that tries to set a floor. *Why:* a confidentiality floor that a data row can
lower stops protecting anything.

```diff
--- a/planning/plan_parts/P6B.md
+++ b/planning/plan_parts/P6B.md
@@ §38.4
+pub const CA_PRC_2207G_MIN_OPERATIONS: u8 = 3; // E883; statutory constant, never a record field
+pub const TOARC_MIN_CLIENTS: u8 = 3;           // E848
+pub const TOARC_MIN_REPORTING: u8 = 2;         // E848
+
 #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
 pub enum ConfidentialityPredicateKind {
-    CaPrc2207g { min_mining_operations: u8, check_joint_differencing: bool }, // >= 3 operations (E883)
-    ToarcMunicipal { min_clients: u8, min_reporting: u8 },                    // >= 3 clients, >= 2 reporting (E848)
+    CaPrc2207g { lead_agency_grouping: LeadAgencyGroupingRef }, // floor is the constant; differencing always runs
+    ToarcMunicipal { grouping: ToarcGroupingRuleRef },          // proximity, then historical grouping (E848)
@@ §38.9 GATE-DATA-01 controls
-joining two inputs in either order produces the identical canonical `ConfidentialityPredicateSet`; and (4)
-narrowing any predicate without an explicit versioned scope/authority revision refuses (`FQUARRY-REF-252`). Include
+joining two inputs in either order produces the identical canonical `ConfidentialityPredicateSet`; (4) narrowing
+any predicate without an explicit versioned scope/authority revision refuses (`FQUARRY-REF-252`); and (5) a
+`registries/sources.toml` row that supplies its own count floor or a differencing switch fails strict decoding
+(`FQUARRY-REF-252`). Include
```

### R5-cc_1-06 — Local model routes: a rider failure is FQUARRY-REF-269; 535 covers broker, endpoint and canary

**Analysis.** P6A §35.6 defines `FQUARRY-REF-535` as "Local model worker broker, endpoint, canary or licence
breach", with `fquarry doctor --json` as the remedy. P5 §34 repeats it. ADJ-P-9 sets the rider default: "such
evaluation runs are not admitted (`FQUARRY-REF-269`)". P6B §38.6 gives 269 the remedy that resolves it:
`fquarry policy rider-status --show-open OPEN-LIC-1`.

A local model route with a missing or stale `RiderDisposition` therefore has two codes. Both exit 7, but their
remedies differ, and `doctor` cannot show the disposition the agent needs. G-RT-1 also folds "GATE-LIC-01
clearance" into the 535 check.

**Rationale.** Each condition gets one code: 269 for the rider, as the ruling names, and 535 for confinement
failures. *Why:* a refusal is only as useful as the next action it names.

```diff
--- a/planning/plan_parts/P6A.md
+++ b/planning/plan_parts/P6A.md
@@ §35.5 G-RT-1
   workers, verify `LocalModelWorkerSpec` broker confinement (no network, host filesystem or sealer access),
-  `GATE-LIC-01` clearance and canary silence before dispatch (`FQUARRY-REF-535`, ADJ-E1-44). Use
+  `GATE-LIC-01` clearance (`FQUARRY-REF-269` on a missing or stale `RiderDisposition`, ADJ-P-9) and canary silence
+  before dispatch (`FQUARRY-REF-535`, ADJ-E1-44). Use
@@ §35.6
-| FQUARRY-REF-535 | 7 | Local model worker broker, endpoint, canary or licence breach | `fquarry doctor --json` |
+| FQUARRY-REF-535 | 7 | Local model worker broker, endpoint or canary breach (rider failure: 269, §38.6) | `fquarry doctor --json` |
@@ PART-REGISTERS
-FQUARRY-REF-535 | Local model worker broker, endpoint, canary or licence breach, exit 7 | §35.6
+FQUARRY-REF-535 | Local model worker broker, endpoint or canary breach, exit 7 (rider failures use 269) | §35.6
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ §34 (seam; P5 owner)
-A local model route dispatches only under P6A §35.4's `LocalModelWorkerSpec`. A broker, endpoint, canary or licence
-breach refuses with `FQUARRY-REF-535` (exit 7, `fquarry doctor --json`).
+A local model route dispatches only under P6A §35.4's `LocalModelWorkerSpec`. A broker, endpoint or canary breach
+refuses with `FQUARRY-REF-535` (exit 7, `fquarry doctor --json`); a missing or stale rider disposition refuses with
+`FQUARRY-REF-269` (exit 7, `fquarry policy rider-status --show-open OPEN-LIC-1`).
```

`GEN_registers.md` line 969 carries the same 535 description. It should be regenerated from the edited part, not
hand-edited.

### R5-cc_1-07 — GATE-SCOPE-01: state the negative-control denominator exactly

**Analysis.** §36.7 says "detect all 10 negatives", then lists 10 items plus a parenthetical "(plus an
intentionally defective shared domain helper …)". Item 9 combines two mutations with "or": an untracked generated
source and an ambient environment input. These guard two separate `CleanBuildManifest` fields
(`generated_sources` and `allowlisted_env`), so a single "or" control would leave one field untested. The real
roster is therefore 12, and a verifier can count it as 10, 11 or 12. GATE-VERIFY-01 reconciles stage rosters by
count (§41.2, BD-065). With an ambiguous denominator, a receipt covering 10 of the 12 cases can still be filed as
complete. P8's M0 row gives no count.

**Rationale.** Number the controls, give each its own receipt, and put the count in the stage row. *Why:* a gate's
operating characteristic is its exact denominator.

```diff
--- a/planning/plan_parts/P6A.md
+++ b/planning/plan_parts/P6A.md
@@ §36.7 GATE-SCOPE-01
-  control suite, accept 1/1 known-good scope and detect all 10 negatives: unscheduled local crate (incl. a 13th main
-  member at the M1 ceiling), out-of-milestone verb, forbidden edge, drifted feature manifest, silent stand-in for a
-  missing real input, active alias to an unavailable route, unparseable refusal remedy, injected `.github/workflows`
-  file, mutated untracked generated source or ambient env build input (must fail or change manifest digest), and a
-  UID-only rerun claiming `Implementation` or `EmpiricalMeasurement` independence (plus an intentionally defective
-  shared domain helper caught by an independent boundary oracle, ADJ-E1-41). In the independent milestone bundle
+  control suite, accept 1/1 known-good scope and detect 12/12 negatives, each with its own receipt: (1) unscheduled
+  local crate (incl. a 13th main member at the M1 ceiling), (2) out-of-milestone verb, (3) forbidden edge, (4)
+  drifted feature manifest, (5) silent stand-in for a missing real input, (6) active alias to an unavailable route,
+  (7) unparseable refusal remedy, (8) injected `.github/workflows` file, (9) mutated untracked generated source and
+  (10) ambient env build input (each must fail or change the manifest digest), (11) a UID-only rerun claiming
+  `Implementation` or `EmpiricalMeasurement` independence, and (12) an intentionally defective shared domain helper
+  caught by an independent boundary oracle (ADJ-E1-41). In the independent milestone bundle
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ §45.3 M0 GATE-SCOPE-01
-| M0 | GATE-SCOPE-01 | exact M0 membership: 7 main plus `xtask`, ≤ 2 ingest, verb scope; clean immutable `CleanBuildManifest` (ADJ-E1-41); no `.github/workflows` path (ADR-VERIFY-08); typed independence checks and the duplicate-stage-id bundle control | exit | WP-01 | BD-001 | date moves (KILL-SCOPE-1) |
+| M0 | GATE-SCOPE-01 | exact M0 membership: 7 main plus `xtask`, ≤ 2 ingest, verb scope; clean immutable `CleanBuildManifest` (ADJ-E1-41); no `.github/workflows` path (ADR-VERIFY-08); typed independence checks; 1/1 positive and 12/12 §36.7 negatives; the duplicate-stage-id bundle control | exit | WP-01 | BD-001 | date moves (KILL-SCOPE-1) |
```

### R5-cc_1-08 — GATE-MATDB-01: one list of date-moving failures in the home text and in P8

**Analysis.** The home text and P8 disagree on which failures move the date:

- Home (§37.7): "A licence, custody or integrity breach keeps the applicable exit open".
- P8, M0 and M1 rows: "date moves on licence or confidentiality failure".

Each list names something the other omits. P8 omits custody and integrity, and the swapped-claim-mapping control
is an integrity control. §45.1 does not close the gap: GATE-MATDB-01 is not in its list of always-safety gates, and
for a mixed row it protects only "the named safety failure", which P8 names as licence or confidentiality. Read
literally, P8 therefore lets a swapped-mapping failure narrow to "independently proved eligible local cards after
pack parity failure", which the home text forbids. The narrowed cards do not read the pack index, so the practical
harm is small, but the register must match the home text.

The home sentence "For failed pack parity, `narrow:` release independently verified fixed fixtures" sits after
the M1 loader sentence and is the M1 fallback. P8 names it "after loader failure", and the home text should say
the same.

```diff
--- a/planning/plan_parts/P6A.md
+++ b/planning/plan_parts/P6A.md
@@ §37.7 GATE-MATDB-01
-  FrankenSim build (`GATE-VERIFY-03`, `WP-12/BD-026`). For failed pack parity, `narrow:` release independently
+  FrankenSim build (`GATE-VERIFY-03`, `WP-12/BD-026`). For failed M1 loader parity, `narrow:` release independently
@@
-  local cards after pack parity failure (§45.3). A licence, custody or integrity breach keeps the applicable exit
-  open (§45.1).
+  local cards after pack parity failure (§45.3). A licence, confidentiality, custody or integrity failure (incl. the
+  swapped-claim-mapping control) moves the date at either milestone (§45.1).
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ §45.3 GATE-MATDB-01 (M0 and M1 rows)
-| M0 | GATE-MATDB-01 | one lawful positive dual pack and 5/5 negatives before bulk authoring | exit | WP-10 | BD-021 | date moves on licence or confidentiality failure; narrow: independently proved eligible local cards after pack parity failure |
+| M0 | GATE-MATDB-01 | one lawful positive dual pack and 5/5 negatives before bulk authoring | exit | WP-10 | BD-021 | date moves on licence, confidentiality, custody or integrity failure (incl. the swapped-claim-mapping control); narrow: independently proved eligible local cards after pack parity failure |
-| M1 | GATE-MATDB-01 | M1 loader path, or the admitted fixed-fixture fallback with its own receipt | exit | WP-12 | BD-026 | date moves on licence or confidentiality failure; narrow: independently proved fixed fixtures after loader failure |
+| M1 | GATE-MATDB-01 | M1 loader path, or the admitted fixed-fixture fallback with its own receipt | exit | WP-12 | BD-026 | date moves on licence, confidentiality, custody or integrity failure (incl. the swapped-claim-mapping control); narrow: independently proved fixed fixtures after loader failure |
```

### R5-cc_1-09 — Two broken sentences in P6A, and one registry home pointer

**Analysis.** An earlier substitution broke two sentences. §35.1 ends a sentence mid-phrase ("in its `fmine-*`" then
"Its `fsqlite` …"). §39.7 reads "Pinned-build runtime qualification remains verification runner …", which has no
verb phrase and leaves unclear whether the qualification is pending. Both appear in FACT paragraphs that a fresh
agent reads as evidence status. Separately, PH H.1 gives §36 as the home of `registries/lifts.toml`; the only
definition is P6A §37.4 (`xtask check-lifts`, `check-lift-drift`).

```diff
--- a/planning/plan_parts/P6A.md
+++ b/planning/plan_parts/P6A.md
@@ §35.1
-not yet on a remote branch (`OPEN-PROG-3`, ADJ-E1-38). Mining has zero `asupersync::` Rust use sites in its `fmine-*`
-Its `fsqlite` dependency explains why a runtime can appear in a lockfile without supervising an ordinary command
-(E531, E533–E535, P00-BASELINE). A package graph, a working normal-route witness and a durability witness each
-answer a distinct admission question.
+not yet on a remote branch (`OPEN-PROG-3`, ADJ-E1-38). Mining has zero `asupersync::` Rust use sites in its
+`fmine-*` crates. Its `fsqlite` dependency explains why a runtime can appear in a lockfile without supervising an
+ordinary command (E531, E533–E535, P00-BASELINE). A package graph, a working normal-route witness and a durability
+witness each answer a distinct admission question.
@@ §39.7
-`planning/brenner/deliverables/scripts/x7_agy2_b8_audit.py`, ADJ-E1-38). Pinned-build runtime qualification remains
-verification runner (`rch`/`dsr`, ADJ-E1-48) and record exact argv, byte counts, exit and envelope, body and binary
-digests, receipts and effect-count oracle.
+`planning/brenner/deliverables/scripts/x7_agy2_b8_audit.py`, ADJ-E1-38). Pinned-build runtime qualification is
+pending: run it on the verification runner (`rch`/`dsr`, ADJ-E1-48) and record exact argv, byte counts, exit and
+envelope, body and binary digests, receipts and effect-count oracle.
--- a/planning/plan_parts/PH_lead.md
+++ b/planning/plan_parts/PH_lead.md
@@ H.1
-| `registries/lifts.toml` | code lifted from sibling repositories, with source commit and licence | lift checks | — | §36 |
+| `registries/lifts.toml` | code lifted from sibling repositories, with source commit and licence | lift checks | — | §37 |
```

## 3. Rulings challenged

None. R5-cc_1-03 keeps ADJ-E1-23's class at property support and adds the selection record the ruling asks for.
R5-cc_1-01 applies ADR-ACCT-25 and ADJ-E1-36 as written: the native manifest is evaluated before any outer
protocol, and the completeness proof stays in the domain.

## 4. Checked and fine

**E1 integration (P6A).** A03/ADJ-E1-38: `SourcePin` with full commit, bundle digest and `EvidenceStatus`;
INV-SUB-4; GATE-VERIFY-04 cross-reference. A07/ADJ-E1-41: ADR-SCOPE-04, `CleanBuildManifest`, typed independence
in INV-SCOPE-2 and G-SCOPE-2. A08/ADJ-E1-42: `ParallelKernelAdmission` with the serial reference kept and
INT-NUM-001 at 1/4/16 threads. A14/ADJ-E1-48: `rch`/`dsr` everywhere and zero `.github/workflows` in
INV-SCOPE-1. B13/ADJ-E1-35: ADR-ACCT-21 and the §39.7 closing paragraph keep FA parity apart from GATE-ACCT-03.
B14/ADJ-E1-36: `FaCapabilityEvidence` and the four-state UA-FA evidence column. P01/ADJ-E1-01: the FrankenSim
decreasing-order note is an ordering check, and KA-AGG-14 recomputes as x = (200/9, 400/3), p = (200/3, 100/3),
total 100, with the wrong-direction total 250/3. A10/ADJ-E1-44: `LocalModelWorkerSpec` and G-RT-1 confinement.

**E1 integration (P6B).** I06/ADJ-E1-17: `ConfidentialityPredicateSet` with commutative join and the four
conjunction controls. I11/ADJ-E1-21: `LineageRole` and `residual_witness`. B02/ADJ-E1-24: F.3 item 5(vii) and
the own-transaction rule. I14/ADJ-E1-22: the §38.7 separate-axes paragraph. B09/B15/ADJ-E1-31: MVC-2 wording,
with 13/49 days as the ruling's planning sensitivities. A02/ADJ-E1-37: every registry path appears in PH H.1.

**Applied seams.** The P6A rows landed: §35.7 puts live admission on WP-04/BD-066, §37.4 places the contract-layer
references, and §39.4 has decimal strings, signed bytes and the P2 §13 durability and reader reuse. The P6B
KA-AGG-38 row landed, and P4 cites §38.9. The 460/462 row did not land (R5-cc_1-02). The lineage row landed apart
from the variant name (R5-cc_1-04).

**Stage register.** These rows match their home text on milestone, treatment, WP, bead and fallback:
GATE-SUB-STABLE-01, GATE-STACK-USE-01, INT-AS-001 (M0, M1), INT-NUM-001 (three rows), GATE-SCOPE-01 (M0 BD-001,
M1 BD-064), GATE-FSIM-DRIFT, GATE-VERIFY-03 (M2, M3), GATE-ACCT-02, GATE-FA-01 M4, GATE-DATA-01/02/03,
GATE-LIC-01, GATE-GEO-04 (both stages) and GATE-FCST-01. So do beads BD-001, -010, -011, -016, -018, -019, -020,
-021, -026, -042, -052, -053 and -066, and work packages WP-01, -04, -08, -10, -12 and -18. The mismatches are
GATE-FA-01 M0/M1 (R5-cc_1-01) and GATE-MATDB-01 (R5-cc_1-08); the GATE-SCOPE-01 M0 count is R5-cc_1-07.

**Arithmetic (`python3 -I`).** These recompute exactly:
- `1 − 0.05^(1/1000)` = 0.2991 %.
- `floor((8192 − 65)/73)` = 111 rows, with 8,168/8,241/9,409 B at 111/112/128 rows.
- 4,096 × 2 × 68 = 557,056 posts, and × 0.118 s ≈ 65,733 s.
- 6,218/6,397 = 97.20 %; 70.699661/250 = 28.2799 %; 85.340289/400 = 21.3351 %.
- 41.0/6.0 = 6.8×; 1,059/4,334 = 24.43 %; 2,963/6,029 = 49.15 %; 113/589,105 = 0.0192 %.
- 43 + 42 = 85 cells; $3.0M ÷ $4.00/st = 750,000 st/yr; 1.5 Mst ÷ 15.3 st/h ≈ 98,039 h; 90 − 35 − 25 = 30.

**Other checks.** Refusal codes borrowed from other parts (116, 204, 210, 232, 301, 310, 831, 872, 873) agree with
their owners' exit codes. The PRC §2207(g) lead-agency combining rule is supported by MOR claim C144 (P04-C08).
E1 also verified that FA `455fd0fd` and FrankenSim `1db0c11699` are unpushed, and P6A states this correctly.

REVIEW R5 DONE planning/review/R5_cc_1_on_P6A-P6B.md changes=9 structural=0 major=3
