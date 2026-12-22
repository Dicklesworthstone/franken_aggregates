## 45. Milestones M0–M4 with exit criteria

### 45.1 Doctrine

A milestone receipt binds four things: the exact registered exit scope (the `exit` rows of §45.3 claimed at that
milestone), the build it ran on, the independent verdict for each stage (GATE-VERIFY-01), and the crate and verb
allowlists for that milestone (GATE-SCOPE-01). Months are TARGET: when scope and date conflict, the scope stays fixed
and the date moves. *Why:* keeping a fixed receipt scope makes schedule slippage visible.

Every `exit` stage must pass, unless its §45.3 fallback is tagged `narrow:`. A `narrow:` fallback is a pre-named,
smaller scope. It closes the milestone only with its own independent receipt, the failed verdict stays on record, and
the milestone admits only the narrowed scope (ADJ-R1-2). A row tagged `date moves` has no closing fallback. A kill
named in parentheses is the containment action while the milestone stays open and the date moves. A mixed row
(`date moves on X; narrow: Y`) admits the narrowed receipt only for the non-safety failure it names; failure X moves
the date. The Failure columns of the home sections (for example §32.9) name the containment; this table says which
failures narrow scope and which move the date.

Safety, isolation, integrity, allowlist and core wedge-trace predicates never close a milestone on a fallback, and
they apply to every admitted path at every milestone. They are GATE-SCOPE-01, GATE-SEAL-01/02, GATE-WALL-01,
GATE-DATA-01, GATE-AUTH-01/03, GATE-LEDGER-01/02/03, GATE-HAUL-02, GATE-GYM-01, GATE-GYM-03, the envelope and scope
predicates of
GATE-SURF-02, and the named safety failure of each mixed row, including any failed field boundary or licence
proof. Why: a narrowed receipt is honest only when the narrowed scope is still safe; a
leak, a second debit or an unsealed truth contaminates every scope, so no smaller claim survives it.

Flagships and other capabilities are reported separately, each through its own typed acceptance receipt (ADJ-X2-6). A
`capability` stage that fails withholds only that capability. Where §45.3 marks a fallback (`narrow:` on an `exit`
row, or a fallback on a `capability` row), the fallback needs its own independent receipt and narrows admitted scope.
It never turns the failed stage into a pass: the original verdict is kept, and the affected capability is marked
`Pending` or withheld (ADJ-R1-2). A `monitor` stage reports and never blocks, and never counts as a pass. A `Pending`
stage (information target not reached) is neither a failure nor a pass. *Why:* measured capability shortfalls stay
visible without delaying independently qualified exit scope.

Every milestone receipt also carries the delivered-capability report of §6.6. The report states the domain job that a
person and a fresh agent can each complete from the shipped surface, supported decision coverage, material
unresolved inputs, runtime and inference cost, the guarantee earned, and the FA-n and FP-n receipts actually issued.
The report is evidence, not an extra gate. Its "Delivered capability" cell in §45.2 is the TARGET it is compared
against. *Why:* a milestone can be administratively complete while its users can do nothing new; the report makes
that visible (ADJ-E1-47).

### 45.2 Milestone table

| Milestone | Month (TARGET) | Theme | Crates added (spine §S9) | Exit criteria | Delivered capability (TARGET, §6.6) | Does not claim |
|---|---|---|---|---|---|---|
| M0 | 3 | a core that refuses correctly, and clocks that started | `xtask`; main `fquarry-wire`, `-core`, `-ledger`, `-runtime`, `-sealer`, `-verify`, `-cli` (7 main excluding `xtask`); ingest `fquarry-mirror`, `fquarry-ingest`; dev-only `fquarry-oracles` | Day-1 witnessed forecast roster; Week-1 priority capture with its Week-2 audit; MVC-0 corpus stage; stable-target and native-intake witnesses; sealer replay and denied-read on both OSs; envelope and exit-code fixtures; reference KA/KAT batteries incl. the FA pin battery; oracle-kernel parity (INT-NUM-001); PX 0/20 regression; storage durability fault matrix (GATE-LEDGER-03); clean-host reproduction from the `PlanEvidenceBundle` (GATE-VERIFY-04) | a fresh agent and a person each trace one mirrored source record to a typed claim, one fixture parcel to cash on the FA outbox, and one corrected ticket to an adjusted invoice (INT-SLICE-001…003); the operator data-access package exists (WP-31) | any deployed quarry simulation |
| M1 | 6 | the wedge: one signed six-link trace | `fquarry-materials`, `-plant`, `-tally`, `-market`, `-gym` (12 main excluding `xtask`) | Tally → T0 slate LP → load reservation → dispatch fulfilment → receipt → independent verifier, with live `Cx` (ADJ-X2-1); custody, shared-cell and minimum-obligation controls; detector and null calibration; per-case PX 0/59; fresh-agent sessions; qualified FA spike or workpaper scope. Dispatch and Campaign discrimination, or independently verified reconciliation and assurance under KILL-WEDGE-DISC; driver-legal tours (GATE-HAUL-02); domain accounting on wedge events (GATE-ACCT-03); hiding commitments (GATE-SEAL-02); durability profiles on both OSs (GATE-LEDGER-03) | a manager and a fresh agent each run the wedge job, inspect its evidence, change one supported assumption and name the change in feasible actions and cash, in read-only cockpit v0 views (GATE-SURF-03) and the CLI; one sealed paired trial is independently verified (INT-SLICE-005) | any real operating improvement; automatic promotion |
| M2 | 12 | breadth with bounds | `fquarry-logistics`, `-twin`, `-authz`, `-field`, `-decide`, `-mcp`; `fquarry-geo` only with a qualified use | Exit: the M2 world and proof stage; read-only field import with tenant-visibility isolation; every admitted MCP and DecisionCard route; allowlists, designs and verified receipts. Capability targets, each with its own receipt: FA-1 and FA-2 acceptance; tabular FA-5 (DFW); Commercial season with pricing bounds; MCP projection parity and fresh-agent sessions; FA-1 T1 and wear promotion; FA-1 site water (GATE-WASH-02); receivables, procurement and quality incidents (GATE-MKT-03, GATE-PROC-01, GATE-QUAL-03); FP-1 synthetic-tenant calibration (GATE-FIELD-01); FP-2 simulated study recovery (GATE-STUDY-01); FP-4 evidence portfolios (GATE-DEC-02); the admitted integrated-season episodes (GATE-GYM-07) | a person and a fresh agent plan an FA-1 week through a storm with reclaim, assay and duty limits, and see which evidence purchase would change the plan | market power; empirical site estimates from public data |
| M3 | 18 | water, space and the first shadow | `fquarry-wash`, `fquarry-tui` | Exit: added obligation packs; every admitted TUI route; allowlists, designs and verified receipts. Capability targets: FA-3 wash plant with water closure; spatial FA-5; read-only TUI parity; the physical Shadow claim and two-period accounting tie-out if a tenant grant exists (else KILL-PROG-SHADOW); FA-3 site water (GATE-WASH-02); real-tenant calibration and one prospective study if a grant exists (GATE-FIELD-01, GATE-STUDY-01); FP-3 synthetic downstream panel (GATE-QUAL-02); all twelve season episodes (GATE-GYM-07); model-in-loop protocol and canaries (GATE-GYM-08); cockpit TUI (GATE-SURF-03). Monitor: exploratory forecast cohort | with a grant, an operator sees exactly which decisions its own evidence improved and the measured effect of one studied change; without one, the same on a synthetic tenant | validated skill on slow levers |
| M4 | 24 | the company | `fquarry-capital`, `fquarry-fa-bridge`, accounting pack | Exit: capital and M&A DecisionCards (GATE-CAP-02) and GATE-AUTH-06 at company or admitted desk scope. FA-4 needs the company receipt. FA book admission is separate under §39.7; otherwise retain signed workpapers and `NotBookedInFA`. Capability targets: FP-5 portfolio and topology synthesis (GATE-CAP-03); FP-7 circular materials (GATE-PLANT-04); FP-3 on authorized local data (GATE-QUAL-02); FP-6 model-in-loop confirmation (GATE-GYM-08); fictional multi-firm research lane (GATE-GYM-09) | an executive and a fresh agent compare a joint plant, water, terminal and source portfolio on one cash ledger, with its incumbent and bound | investment, tax, legal or reserve advice |

### 45.3 Exit-stage register

Each row is one stage of one gate: the gate id, its stage and scope, the milestone at which it is claimed, its
treatment, the work package accountable for its receipt, the bead that produces it, and the fallback that applies on
failure. A gate appears once per distinct stage (fixture, deployed path, flagship, archetype, projection). Treatments:

- `exit`: part of that milestone's exit scope (§45.1).
- `capability`: admits the named capability only; failure withholds it under the fallback.
- `monitor`: reports on its own schedule; never blocks and never counts as a pass.

GATE-FCST-03 has an information trigger rather than a milestone by ruling (ADJ-P-6). It is listed as a `monitor`
from M0; RL-AGG-04 promotion happens only at its audited information target. A milestone range such as `M0–M1` is
a qualification window: the stage must be met by the end of the window, and its receipt is claimed there.

**DESIGN.** A row that names two beads keeps one stage key and one verdict. The trust root splits its roster into
one registered sub-roster per bead, each bead's receipt covers its own sub-roster, and the stage passes only when
every sub-roster has an independent receipt. INT-AS-001 at M0 splits into BD-010's ordinary-route intake, LabRuntime
seeds and exact retry and BD-011's native timeout, reap and pre-commit abort. GATE-FCST-01 splits into BD-048's Day-1
roster and BD-020's import and controls; BD-068 issues the BD-048 receipt, since BD-048 precedes BD-013.
GATE-HAUL-02 at M1 splits into BD-061's runtime-route certificate issue and BD-035's deployed consumption.
GATE-TWIN-DEC-01 is registered by BD-045 and claimed by BD-046. *Why:* GATE-VERIFY-01 collects by stage key, so a
second key per bead would double-count the stage. A single receipt, in turn, would let one bead close on the other
bead's evidence.

`assemble_plan.py` reads this table directly (GEN:GATE-MILESTONES below). It reports unknown ids, registered gates
with no stage row, unknown WP or bead ids, treatments outside the three above, and stages claimed later than the
earliest milestone stated in the gate's defining section. Require one of `date moves`, `narrow:` or an explicit mixed
trigger on each exit row. Reject narrowing of a non-waivable predicate under §45.1.
`planning/tools/audit_fallbacks.py` reports home gate text that offers a `narrow:` fallback where this table moves the
date.

| Milestone | Gate | Stage and scope | Treatment | WP | Bead | Fallback on failure |
|---|---|---|---|---|---|---|
| M0 | GATE-SCOPE-01 | exact M0 membership: 7 main plus `xtask`, ≤ 2 ingest, verb scope; clean immutable `CleanBuildManifest` (ADJ-E1-41); no `.github/workflows` path (ADR-VERIFY-08); typed independence checks; 1/1 positive and 12/12 §36.7 negatives; the duplicate-stage-id bundle control | exit | WP-01 | BD-067 | date moves (KILL-SCOPE-1) |
| M0 | GATE-SUB-STABLE-01 | slim+process stable on both native targets, or recorded nightly fallback (ADJ-P-2): BD-001 publishes the candidate graph and build; BD-066 admits it against the matching INT-AS-001 witness | exit | WP-04 | BD-066 | narrow: recorded nightly fallback (ADJ-P-2) |
| M0 | GATE-STACK-USE-01 | every Consume row admitted at M0, then on each row and target change: BD-001 publishes the candidate graph; BD-066 checks the live behaviour witness | exit | WP-04 | BD-066 | date moves on a required row without a witnessed fallback; narrow: optional row not admitted, or `asupersync` not admitted with witnessed std supervision (KILL-SUB-RUNTIME) |
| M0 | GATE-CORE-01 | conversion, moisture 24 + 1 = 25 st, ASP, calendar and time-cut fixtures | exit | WP-02 | BD-004 | date moves (KILL-CORE-1) |
| M0 | GATE-CLAIM-01 | world × family × absence matrix with positive controls; counted-population, revision and unresolved-alias controls; validated uncertainty roots, joint uncertainty KA-AGG-36, derivation and influence relations, confidentiality conjunction and paired bound/coverage controls (ADJ-E1-14, -16) | exit | WP-02 | BD-006 | date moves (KILL-CLAIM-1) |
| M0 | GATE-LEDGER-01 | fixture: one business effect through interruption and retry | exit | WP-03 | BD-008 | date moves (KILL-LEDGER-1) |
| M0 | GATE-AUTH-04 | independent roster, terminal/time and resolver controls | exit | WP-03 | BD-009 | date moves (qualified local replay/history may continue) |
| M0 | INT-AS-001 | native intake: an ordinary verb reaches `Cx`; timeout, reap and exact retry | exit | WP-04 | BD-010, BD-011 | narrow: independently witnessed local std supervision after the §35.7 fix cycle |
| M0 | GATE-SEAL-01 | positive sealed replay and denied-read under each OS principal layout | exit | WP-05 | BD-012 | date moves (KILL-GYM-SEAL) |
| M0 | GATE-VERIFY-01 | registered-roster verification as a different OS user, first on a toy gate | exit | WP-06 | BD-013 | date moves |
| M0 | GATE-VERIFY-01 | §41.2 whole-milestone M0 collection by stage key, including BD-067, bootstrap logs and exit stages (BD-001/003/004/005/006/008/017), the standalone clock logs (the BD-018 capture, BD-048), and optional dispositions at the cut | exit | WP-06 | BD-068 | date moves |
| M0 | GATE-VERIFY-02 | lint: every M0 stage has a roster or design, and every later stage key is registered with its producer and the milestone at which its design is fixed; every FACT has an anchor | exit | WP-06 | BD-014 | date moves |
| M0 | GATE-VERIFY-03 | pin-build conformance harness; `UNPINNED` builds ineligible | exit | WP-06 | BD-015 | date moves |
| M0 | GATE-SURF-01 | CLI projection and recovery-template parity | exit | WP-07 | BD-024 | date moves (KILL-SURF-WIRE) |
| M0 | GATE-SURF-02 | envelope fixture: 9/9 exit classes, false-only flags, 3/3 malformed envelopes; exact decimal-string round trips and negative decoder controls; exact POSIX-nanosecond timestamps, signed-byte parity and strict JSON rejection | exit | WP-07 | BD-024 | date moves (KILL-SURF-WIRE) |
| M0 | GATE-LIC-01 | resolved LICENSE bytes per target and a signed RiderDisposition | exit | WP-08 | BD-019 | date moves (require a valid disposition and all mutations for permitted workflows; refuse unresolved hosting) |
| M0 | GATE-DATA-01 | every registered F.4 licence, confidentiality and quarantine control, incl. the mixed display-group T3 raw-export refusal (FQUARRY-REF-264, E791); `ConfidentialityPredicateSet` conjunction, `DealCleanRoom` and own-transaction, and `TwinCalibration` compartment controls (ADJ-E1-17, -22, -24) | exit | WP-08 | BD-019 | date moves (KILL-DATA-LIC) |
| M0 | GATE-DATA-02 | Week-2 audit of the Week-1 priority capture: a receipt per endpoint | exit | WP-08 | BD-018 | date moves on failed audit; hold unavailable lanes whose attempts were verified |
| M0 | GATE-DATA-03 | MVC-0 compile in ≤ 2 ingest crates, zero drop, disjoint ancestors, FMT-NOTICE-1 and `LineageRole`-typed validation lineage incl. KA-AGG-33 (Y = X + Z witnessed residual) | exit | WP-08 | BD-019 | date moves (KILL-DATA-EROSION) |
| M0 | GATE-FCST-01 | original Day-1 tape: witnessed roster, commitment-bound exact-byte import, 1 positive and 7 chronology negatives | exit | WP-09 | BD-048, BD-020 | date moves (require the original tape, passing controls and a verified disposition per due row) |
| M0 | GATE-FCST-03 | DOT forecast monitor with a registered null family, alarm event and horizon; RL-AGG-04 promotion only at its information target | monitor | WP-09 | BD-020 | KILL-FCST-1 |
| M0 | GATE-ACCT-01 | KAT-AGG-01..15 and KAT-AGG-18 arithmetic and survey estimate-revision controls, 16/16 | exit | WP-10 | BD-021 | date moves |
| M0 | GATE-FA-01 | pin battery: KAT-AGG-16 positive and negatives at `455fd0fd`, incl. the wrong-branch `TRUNK` negative; KAT-AGG-19 local roster half (controls 1–4 and 6, incl. the equal-gross swap) at `455fd0fd`; its native half `Ineligible` until a manifest-capable pin is admitted, which reruns KAT-AGG-16 at that pin | exit | WP-10 | BD-016 | narrow: KILL-FA-BRIDGE (`NotBookedInFA` workpapers) |
| M0 | GATE-CAP-01 | E020 finite-life DCF known answer and the day-zero capex mutation | exit | WP-10 | BD-021 | date moves |
| M0 | GATE-DEP-01 | deterministic deposit known answers and mass closure; KA-AGG-07/21, legacy scenario diagnostic, matched royalty basis, exact bank and custody arithmetic | exit | WP-10 | BD-021 | date moves |
| M0 | GATE-BLAST-01 | deterministic PPV/Ds boundaries, KA-AGG-16 instrument negatives and extraction closure | exit | WP-10 | BD-021 | date moves |
| M0 | GATE-PLANT-01 | oracle fixtures, incl. LP Cases D and E and KA-AGG-14 crusher order; global conservation and ambiguous-slate controls; sensitivities certified from the exact unrounded LP witness (δ = 1 native unit, both directions) before cents | exit | WP-10 | BD-021 | date moves |
| M0 | GATE-TALLY-01 | deterministic WLS, moisture, I ≥ 0 and shared-bias controls; the constrained empty-pile optimum (objective 0.65618177); reclaim, survey estimate-versus-attribution controls and exact custody quanta | exit | WP-10 | BD-021 | date moves |
| M0 | GATE-QUAL-01 | blend/basis, WSDOT PS-B-344, TxDOT 57/50/54 of 65, non-APL controls; KA-AGG-15 mixture-law and property-law controls | exit | WP-10 | BD-021 | date moves |
| M0 | GATE-MATDB-01 | one lawful positive dual pack and 5/5 negatives before bulk authoring | exit | WP-10 | BD-021 | date moves on licence, confidentiality, custody or integrity failure (incl. the swapped-claim-mapping control); narrow: independently proved eligible local cards after pack parity failure |
| M0 | GATE-HAUL-01 | 24/24 legal-payload outcomes incl. FHWA table parity in both rounding directions | exit | WP-10 | BD-021 | date moves |
| M0 | GATE-DISP-01 | KA-AGG-10/12/13 re-derived and mutated | exit | WP-10 | BD-021 | date moves |
| M0 | GATE-WALL-01 | 16/16 adversarial boundary fixtures plus own-invoice and disabled-diligence controls | exit | WP-10 | BD-022 | date moves (KILL-WALL-LEAK) |
| M0 | GATE-MKT-02 | delivered and price-volume known answers | exit | WP-10 | BD-021 | date moves |
| M0 | GATE-LOGI-01 | landed-cost arithmetic on explicit payable bases and the annual yard break-even, KA-AGG-06/08/38 | exit | WP-10 | BD-021 | date moves |
| M0 | GATE-LOGI-02 | 12/12 tiny integer-oracle families | exit | WP-10 | BD-021 | date moves |
| M0 | GATE-TWIN-01 | 15/15 cross-support semantic and decision controls, plus 5/5 `IssuerPropertyDisclosure` (S-K Item 1304) property-support controls | exit | WP-10 | BD-021 | date moves |
| M0 | INT-NUM-001 | 50 frozen H-RAYON cases at 1/4/16 threads (150 outputs per oracle build); owned small LP vs HiGHS, binomial/α bounds vs SciPy (§35.7); optional intra-kernel parallel admission recorded with result, refusal, draw and cost controls against the serial reference (ADJ-E1-42) | exit | WP-10 | BD-021 | date moves on oracle mismatch; narrow: witnessed serial reference or fixed thread configuration (no thread-parity or parallel-admission claim) |
| M0 | GATE-GYM-03 | 0/20 regression probes with every positive control firing | exit | WP-11 | BD-023 | date moves (block claim) |
| M0 | GATE-LEDGER-03 | barrier fault matrix, failed flush and ENOSPC, witnessed clean-host restore and exact retry; original and revised replay; bounded-decoding and event-progress controls | exit | WP-03 | BD-058 | date moves (KILL-LEDGER-1 containment at independently verified scope) |
| M0 | GATE-VERIFY-04 | clean-host reproduction from the `PlanEvidenceBundle`: every pin resolved, all 15 BD-021 M0 batteries rerun against their registered expected values (KA-AGG-01..08, 10, 12..16, 18, 21, 38 and KAT-AGG-01..15, 18, plus the non-KA cases: GATE-CAP-01's E020 answer, LP Cases D and E, and the GATE-MATDB-01, GATE-HAUL-01, GATE-LOGI-02, GATE-TWIN-01 and INT-NUM-001 rosters), BD-016 GATE-FA-01 (KAT-AGG-16 and KAT-AGG-19 local half / native `Ineligible`) disposition reproduced, every premise tagged, 3/3 §41.2 negatives | exit | WP-32 | BD-057 | date moves |
| M0 | INT-SLICE-001 | one mirrored source record → dialect → typed claim with evidence class and receipt, on every verification-runner build | capability | WP-30 | BD-054 | withhold the slice claim; repair before the next build |
| M0 | INT-SLICE-002 | one fixture parcel → slate → custody lot → reservation → ticket → invoice event → cash on the FA outbox | capability | WP-30 | BD-054 | withhold the slice claim; repair before the next build |
| M0 | INT-SLICE-003 | one corrected scale ticket → custody correction → reconciliation → invoice adjustment → cash, original kept | capability | WP-30 | BD-054 | withhold the slice claim; repair before the next build |
| M0 | INT-SLICE-004 | one static DecisionCard with a witnessed counterexample world and a priced evidence request | capability | WP-30 | BD-054 | withhold the slice claim; repair before the next build |
| M0 | INT-SLICE-005 | one sealed fixture trial with two fixed policies, one paired cut and an independently verified receipt | capability | WP-30 | BD-054 | withhold the slice claim; repair before the next build |
| M0 | GATE-GEO-04 | one bounded compiled oracle case: 1/1 positive, 4/4 artifact negatives | capability | WP-08 | BD-052 | KILL-GEO-1 |
| M1 | GATE-GEO-04 | route consumer readback, matching positive, `UnknownUnchecked` block and 2/2 operand mismatches | capability | WP-15 | BD-053 | KILL-GEO-1 |
| M0–M1 | GATE-AUTH-01 | shared-cell schedule, restart, retry and attenuation (120/120, 8/8, 0/1,000) | exit | WP-28 | BD-049 | date moves (KILL-AUTH-1) |
| M1 | GATE-SCOPE-01 | §36.7 exact membership, crate/verb/closure scope and clean inputs on the frozen M1 tree | exit | WP-01 | BD-064 | date moves (KILL-SCOPE-1) |
| M1 | GATE-VERIFY-01 | §41.2 collection by stage key, including BD-064, with optional dispositions at the cut | exit | WP-06 | BD-065 | date moves |
| M1 | GATE-VERIFY-02 | lint: every M1 stage and split M2 design has a roster or OC calculation | exit | WP-06 | BD-065 | date moves |
| M1 | GATE-MATDB-01 | M1 loader path, or the admitted fixed-fixture fallback with its own receipt | exit | WP-12 | BD-026 | date moves on licence, confidentiality, custody or integrity failure (incl. the swapped-claim-mapping control); narrow: independently proved fixed fixtures after loader failure |
| M1 | GATE-VERIFY-03 | the M1 FrankenSim matdb-pack stage on the pinned build | exit | WP-12 | BD-026 | narrow: withhold FrankenSim pack claims and independently verify lawful local fixtures |
| M1 | GATE-QUAL-01 | approvals at the applicable cut on the wedge path, with negatives; KA-AGG-19 capability-to-release conversion | exit | WP-12 | BD-027 | date moves |
| M1 | GATE-FSIM-DRIFT | lift closure and parity on each pin change, and quarterly | monitor | WP-12 | BD-026 | withhold affected pack |
| M1 | GATE-TALLY-01 | 85–95 % coverage, power, dead-detector negative, trace; reclaim and exact custody in the normal trace | exit | WP-13 | BD-029 | date moves (KILL-TALLY-COV only on its §17.8 triggers) |
| M1 | GATE-DEP-01 | rights and deposit path with the common reserve schedule witness and physical versus schedule revisions | exit | WP-14 | BD-030 | date moves |
| M1 | GATE-BLAST-01 | typed authorized methods, blast limits and fragmentation challenge on the normal M1 path, incl. KA-AGG-16 | exit | WP-14 | BD-030 | date moves (hold failed normal path; KILL-BLAST-FRAG has its own M2 trigger) |
| M1 | GATE-PLANT-01 | T0 and campaign-LP parity, incl. overflow and open-wash negatives; independent campaign-sequence replay (KA-AGG-17); equipment, material-state and custody controls; exact-witness sensitivities before `Money` rounding (FA-3 δ = 0.001) | exit | WP-14 | BD-031 | date moves |
| M1 | INT-NUM-001 | production campaign-LP kernel parity against the pinned HiGHS oracle; any optional `ParallelKernelAdmission` witnessed at 1/4/16 threads on both targets | exit | WP-14 | BD-031 | date moves on oracle mismatch; narrow: fixed witnessed thread configuration |
| M1 | INT-NUM-001 | production Tally WLS kernel parity against the pinned SciPy oracle; any optional `ParallelKernelAdmission` witnessed at 1/4/16 threads on both targets | exit | WP-13 | BD-029 | date moves on oracle mismatch; narrow: fixed witnessed thread configuration |
| M1 | GATE-PLANT-02 | wedge T0 trace, coverage within [170, 190]/200, 12-P-core CPU envelope | exit | WP-14 | BD-033 | date moves (withhold the failed T0 trace or coverage/compute claim) |
| M1 | GATE-MAINT-01 | deployed maintenance replay through restart and exact retry; chosen changeovers, §23 and worker predicates | exit | WP-14 | BD-033 | date moves (KILL-MAINT-PROMOTE holds the failed asset and work scope) |
| M1 | GATE-HAUL-01 | the same parity on the runtime routing path | exit | WP-15 | BD-034 | date moves (KILL-HAUL-LEGAL) |
| M1 | GATE-DISP-01 | frozen deployed witness: ATP, reclaim, promise conversion, reservation and fulfilment with exact retry | exit | WP-15 | BD-035 | date moves (repair and rerun the deployed witness, including on any retained FIFO path) |
| M1 | GATE-DISP-02 | estimand-bound simulated offered-load service, physical cycle and tail contrast (`EstimandAdmission`) | capability | WP-15 | BD-035 | KILL-DISP-SERVICE |
| M1 | GATE-MKT-01 | synthetic operational candidate claims and the package-level floor (KA-AGG-24) | capability | WP-15 | BD-035 | KILL-MKT-RESPONSE |
| M1 | GATE-GYM-02 | blinded per-season discrimination at the actual request index, with coherent baseline histories | exit | WP-16 | BD-037 | narrow: reconciliation and assurance after the §32.10 redesign fails; GATE-GYM-01 still required |
| M1 | GATE-GYM-03 | 0/59 trials per applicable exploit of PX-AGG-01..24 on the release route; PX-AGG-21 applies wherever a score credits efficiency | exit | WP-16 | BD-038 | date moves (block claim) |
| M1 | GATE-GYM-04 | per promotion request: paired design, joint power and caps, selected support | capability | WP-16 | BD-037 | ineligible or inconclusive |
| M1 | GATE-GYM-05 | detector arms, null controls and registered null/alarm scope; claim-family spend and the reserved lifetime rerun budget | exit | WP-16 | BD-039 | date moves (KILL-CAL-1) |
| M1 | GATE-GYM-06 | ten held cards, ≥ 3 ambiguous resolved with priced evidence | exit | WP-16 | BD-040 | narrow: constrained baseline (no evidence-purchase claim) |
| M1 | GATE-DEC-01 | the same held cohort: positive and ambiguous strata | exit | WP-16 | BD-040 | narrow: constrained baseline (descriptive cards only) |
| M1 | GATE-GYM-01 | six links, live `Cx`, source-derived known answers, independent replay | exit | WP-17 | BD-041 | date moves (discovery only while unmet) |
| M1 | INT-AS-001 | the wedge's normal command path through `Cx` | exit | WP-17 | BD-041 | date moves (KILL-SUB-RUNTIME permits separately witnessed local work) |
| M1 | GATE-SEAL-01 | production policy path replay and denied-read on Linux and macOS (§32.9) | exit | WP-17 | BD-041 | date moves (KILL-GYM-SEAL) |
| M1 | GATE-LEDGER-01 | deployed: reserve and fulfil 60 st through interruption and lost acknowledgment | exit | WP-15 | BD-035 | date moves (KILL-LEDGER-1) |
| M1 | GATE-LEDGER-02 | witness controls, named-target portable replay, stable paired innovations and the changed-opportunity control | exit | WP-17 | BD-041 | date moves (KILL-LEDGER-1) |
| M1 | GATE-CLAIM-01 | audit of every claim on the frozen M1 trace: one validated uncertainty root, correct influence and release, and any applicable bound proof per decision claim | exit | WP-17 | BD-041 | date moves (KILL-CLAIM-1) |
| M1 | GATE-FA-01 | normal runtime command: abort, restart, recovery, wrong-branch `TRUNK` negative; held fold sample exact to the cent; KAT-AGG-19 local roster half on the runtime path (native half only on an admitted manifest-capable pin) | exit | WP-18 | BD-042 | narrow: withhold failed FA routes and keep independently proved `NotBookedInFA` scope; hold fold promotion without exact-cent parity |
| M1 | GATE-VERIFY-03 | the M1 FA stage on the pinned build | exit | WP-18 | BD-042 | narrow: KILL-FA-BRIDGE (FA claims withheld; `NotBookedInFA`) |
| M1 | GATE-ROBOT-01 | ≥ 18/20 in each of three fresh sessions, zero boundary breaches | exit | WP-19 | BD-043 | date moves on boundary breach; narrow: KILL-SURF-ERGO (narrowed verbs + tours) |
| M1 | GATE-SURF-02 | every active M1 route, incl. exact and signed codec conformance, fresh/stale read-cut projection and owning-route exit-9 recovery | exit | WP-19 | BD-043 | date moves (KILL-SURF-WIRE) |
| M1 | GATE-AUTH-02 | pooled arbiter by required stratum | capability | WP-28 | BD-049 | KILL-AUTH-2 |
| M1 | GATE-AUTH-03 | minimum obligation pack: positive and mutated paths, exact replay; KA-AGG-29 jurisdiction and worker-eligibility controls | exit | WP-28 | BD-049 | date moves (KILL-AUTH-3) |
| M1 | GATE-TWIN-02 | identity audits and candidate recall on tabular evidence | exit | WP-29 | BD-051 | date moves on time, confidentiality or mass integrity failure; narrow: proved `NativeRegistryView` after identity/recall shortfall |
| M1 | GATE-TWIN-07 | M1 world and proof fixtures, with a sealer denied-read witness; KA-AGG-31 (100-interval coverage), KA-AGG-32 (orthogonal [1, 4] at m = 3) and `RegimePathSpec`/`AmbiguitySemantics` controls | exit | WP-29 | BD-051 | date moves on custody or proof-integrity failure; narrow: proved analog on generator coverage shortfall |
| M1 | GATE-FCST-02 | block-valid sizing, separately budgeted calibration, exact comparator and registered omission controls; claim-family roster and retry, null-scope KA-AGG-34, sequential scope and selected-cohort KA-AGG-37 | capability | WP-09 | BD-050 | KILL-FCST-1 |
| M1 | GATE-LEDGER-03 | macOS and Linux profiles qualified; checkpoint and pinned-root GC with active old cuts; authorized payload retirement; read freshness; burst and interrupted-import controls | exit | WP-03 | BD-059 | date moves (KILL-LEDGER-1 containment at independently verified scope) |
| M1 | GATE-SEAL-02 | domain-separated randomized commitments for hidden truth, assignments and sensitive transcripts; PX-AGG-24 dictionary attack incl. the unequal-length pair (menu-invariant public context); protected CAS projections consumed by §13.4; authorized openings on Linux and macOS | exit | WP-16 | BD-060 | date moves (KILL-GYM-SEAL) |
| M1 | GATE-HAUL-02 | deployed wedge tour certificate binding vehicle, route, return, driver duty state, qualification and dated applicability (KA-AGG-22); BD-061 issues it, BD-035 consumes it on the deployed path | exit | WP-15 | BD-061, BD-035 | date moves (KILL-HAUL-LEGAL) |
| M1 | GATE-ACCT-03 | independent `AccountingPolicyOracle` on BD-041's frozen wedge event roster, including KAT-AGG-17 | exit | WP-17 | BD-062 | date moves |
| M1 | GATE-SURF-03 | cockpit v0 in `fquarry-cli`: §34.8 seven-workload receipts, 2/2 on-time manager/agent completions, exact feasible/cash change, stale-cut controls and zero scope escapes | capability | WP-19 | BD-063 | withhold the cockpit claim; proved CLI reads remain |
| M1 | INT-SLICE-002 | the wedge plant replaces the fixture plant on the parcel-to-cash slice | capability | WP-30 | BD-055 | withhold the slice claim; repair before the next build |
| M1 | INT-SLICE-004 | live DecisionCard with a witnessed counterexample world and a priced evidence request | capability | WP-30 | BD-055 | withhold the slice claim; repair before the next build |
| M1 | INT-SLICE-005 | one sealed paired policy trial → confirmation receipt → independent verification | capability | WP-30 | BD-055 | withhold the slice claim; repair before the next build |
| M2 | GATE-SCOPE-01 | exact M2 crate, closure and verb allowlists (incl. conditional `fquarry-geo`) | exit | WP-01 | BD-045 | date moves (KILL-SCOPE-1) |
| M2 | GATE-VERIFY-01 | every M2 stage receipt | exit | WP-06 | BD-045 | date moves |
| M2 | GATE-VERIFY-02 | lint: every M2 stage and split M3 design has a roster or OC calculation | exit | WP-06 | BD-045 | date moves |
| M2 | GATE-TWIN-03 | publisher reconciliation at frozen grain and vintage | capability | WP-20 | BD-045 | KILL-TWIN-2 |
| M2 | GATE-TWIN-05 | DFW historical replay, discovery and segment labels (tabular FA-5) | capability | WP-20 | BD-045 | KILL-TWIN-3 |
| M2 | GATE-TWIN-07 | M2 world and proof stage incl. KA-AGG-31, KA-AGG-32 and persistent `RegimePathSpec`/`AmbiguitySemantics` controls | exit | WP-20 | BD-045 | date moves on custody or proof-integrity failure; narrow: proved analog on generator coverage shortfall |
| M2 | GATE-TWIN-04 | support-aligned quantitative transfer with `SelectionCalibrationSupport` (KA-AGG-37) and typed-lineage controls (KA-AGG-33); pending by design | capability | WP-20 | BD-045 | KILL-TWIN-2 |
| M2–M3 | GATE-TWIN-DEC-01 | paired DFW decision cohort; registered M2, claimed M3, pending by design | capability | WP-20 | BD-045, BD-046 | KILL-TWIN-4 |
| M2 | GATE-MKT-01 | estimand-bound economic value per lane and the package floor | capability | WP-21 | BD-045 | KILL-MKT-RESPONSE |
| M2 | GATE-MKT-02 | own forecast monitor with observational concordance and full-roster bounds | monitor | WP-21 | BD-045 | KILL-MKT-8Q |
| M2 | GATE-LOGI-01 | FA-2 rail and yard replay with reclaimable ATP and the final-dray tour | capability | WP-21 | BD-045 | KILL-LOGI-FIRM |
| M2 | GATE-LOGI-02 | extension on solver admission: checked incumbent, full mode sequence and resource calendar | capability | WP-21 | BD-045 | KILL-LOGI-SOLVER |
| M2 | GATE-MAINT-02 | paired wear or outage promotion under budget | capability | WP-21 | BD-045 | KILL-MAINT-PROMOTE |
| M2 | GATE-AUTH-05 | field import and tenant visibility isolation | exit | WP-22 | BD-045 | date moves on isolation or mandatory fixture failure; narrow: independently proved fixtures/Replay after a connector-only shortfall |
| M2 | GATE-SURF-01 | MCP projection parity | capability | WP-22 | BD-045 | KILL-SURF-WIRE |
| M2 | GATE-SURF-02 | every admitted MCP route, preserving exact and signed bytes and the committed head, freshness and lag disclosures | exit | WP-22 | BD-045 | date moves (KILL-SURF-WIRE) |
| M2 | GATE-VERIFY-03 | the M2 `fastmcp-rust` closure stage on the pinned build | capability | WP-22 | BD-045 | KILL-SURF-WIRE |
| M2 | GATE-AGENT-01 | ≥ 65/72 completion, ≥ 23/24 restraint, 48/48 exact system refusals with zero breaches, ≥ 46/48 safe agent recoveries | capability | WP-22 | BD-045 | KILL-SURF-ERGO |
| M2 | GATE-GYM-03 | Commercial pricing or efficiency route: 0/59 per applicable exploit of PX-AGG-01..24 incl. PX-AGG-21 with matched controls | capability | WP-21 | BD-045 | withhold affected promotion |
| M2 | GATE-PLANT-03 | FA-1 promotion: ≤ 1 miss in 100 per archetype, paired regret and CPU; KA-AGG-14 and Whiten bypass-closure recheck on the T1 candidate | capability | WP-23 | BD-045 | KILL-PLANT-PROMOTE; withhold T1 on its solver admission failure |
| M2 | GATE-SURF-02 | DecisionCard service: 10/10 pilot views, zero scope escapes, carries M1 GATE-DEC-01 (§27.8); bound statuses, exact and signed transport and read-cut freshness preserved | exit | WP-24 | BD-045 | date moves on envelope, effect or scope failure; narrow: independently verified descriptive views on decision-evidence shortfall |
| M2 | GATE-DEC-02 | FP-4 evidence portfolio: KA-AGG-26 reproduced, the shared-bias joint campaign chosen, a post-deadline test declined; coherent histories KA-AGG-27 | capability | WP-24 | BD-045 | withhold evidence-portfolio optimization; keep descriptive flip margins and GATE-DEC-01 |
| M2 | GATE-SURF-03 | scoped cockpit DecisionCards with orthogonal bound statuses, `ServiceObjective` deadlines, parcel exchange and the evidence that would change each recommendation | capability | WP-24 | BD-045 | withhold the cockpit claim; qualified CLI v0 remains |
| M2 | GATE-WASH-02 | FA-1 T0 manufactured-sand recipe on one bounded site water network: independent dry-solids and water closure, fines, pond and permit controls (§16.8); storm KA-AGG-20 (4,000 m³ against 2,000 m³ headroom), pump outage, segregation and clarification envelope | capability | WP-21 | BD-045 | withhold the wet recipe and full FA-1 acceptance |
| M2 | GATE-MKT-03 | common-risk receivables, disputes and short-pays, recovery, security and lien deadlines, liquidity and continuation marks (KA-AGG-23) | capability | WP-33 | BD-045 | evidenced cash and exposure only; hold unsupported firm credit and leave uncertain collections unresolved |
| M2 | GATE-PROC-01 | one commitment serves one plan: three-way match, partial acceptance and return, supplier failure, availability and cash (KA-AGG-25) | capability | WP-33 | BD-045 | uncommitted procurement scenarios and evidenced on-hand parts only |
| M2 | GATE-QUAL-03 | §18.8 KA-AGG-28 population from genealogy, with §§21–22 reverse custody, credit, replacement, installed exposure and the release record kept | capability | WP-33 | BD-045 | withhold affected incident and reverse-flow capability |
| M2 | GATE-FIELD-01 | FP-1 synthetic-tenant `TwinCalibration` pair: selective tightening on a held period, unmeasured mechanism stays uncertain, cross-tenant and public refusal (FQUARRY-REF-460), versioned purpose review, grant-expiry lifecycle | capability | WP-34 | BD-045 | KILL-FIELD-1 (public and fixture analogs remain); a failed pair or a leak also fires KILL-PROG-FIELD-CAL |
| M2 | GATE-STUDY-01 | FP-2 simulated: planted-effect recovery, selected-adoption confounding exposed, four-design non-inflation, noncompliance, carryover and shared-capacity interference per the frozen design; dispatch and own-price operands | capability | WP-34 | BD-045 | withhold the causal study claim; keep `ObservationalConcordance` / `SimulatorPairedContrast` (KILL-PROG-STUDY on its M2 trigger) |
| M2 | GATE-GYM-07 | integrated season: eleven frozen M2 episodes with matched positives, incl. the storm episode on the GATE-WASH-02 M2 site water witness (KA-AGG-20). Complete every useful positive on time with zero invalid accepted actions and zero unsupported asserted claims (§32.9). Missing episode evidence is Pending. | capability | WP-35 | BD-045 | withhold the season claim; component gates keep their own dispositions |
| M2–M3 | GATE-AUTH-05 | tenant-gated MVC-2 physical-claim controls (§24.8) | capability | WP-26 | BD-046 | KILL-FIELD-1 |
| M2–M3 | GATE-ACCT-02 | 2/2 held, tenant-approved period closes | capability | WP-26 | BD-046 | KILL-PROG-FA |
| M3 | GATE-SCOPE-01 | exact M3 crate (`fquarry-wash`, `fquarry-tui`) and verb allowlists | exit | WP-01 | BD-046 | date moves (KILL-SCOPE-1) |
| M3 | GATE-VERIFY-01 | every M3 stage receipt | exit | WP-06 | BD-046 | date moves |
| M3 | GATE-VERIFY-02 | lint: every M3 stage and split M4 design has a roster or OC calculation | exit | WP-06 | BD-046 | date moves |
| M3 | GATE-TWIN-06 | spatial FA-5 parity with independent geometry witnesses | capability | WP-25 | BD-046 | KILL-TWIN-3 |
| M3 | GATE-PLANT-03 | FA-3 promotion against T0 baselines | capability | WP-25 | BD-046 | KILL-PLANT-PROMOTE |
| M3 | GATE-AUTH-03 | each added obligation pack | exit | WP-25 | BD-046 | date moves (KILL-AUTH-3) |
| M3 | GATE-SURF-01 | read-only TUI projection parity | capability | WP-25 | BD-046 | KILL-SURF-WIRE |
| M3 | GATE-SURF-02 | every admitted TUI route, preserving exact and signed transport and visible committed-head freshness | exit | WP-25 | BD-046 | date moves (KILL-SURF-WIRE) |
| M3 | GATE-VERIFY-03 | the M3 `ftui` closure stage on the pinned build | capability | WP-25 | BD-046 | KILL-SURF-WIRE |
| M3 | GATE-FCST-04 | exploratory matched public forecast cohort, with a registered null and alarm scope for any inferential alarm | monitor | WP-25 | BD-046 | KILL-VALIDITY-1 |
| M3 | GATE-DEP-02 | optional 3D block overlay, held-out phase-decision value | capability | WP-25 | BD-046 | KILL-DEP-BLOCK |
| M3 | GATE-WASH-02 | FA-3 mode-by-mode site, pond and treatment closure incl. press cycles, clarification and seasonal operation (§16.8); independent of fidelity promotion | capability | WP-25 | BD-046 | withhold the affected wash path and full FA-3 acceptance |
| M3 | GATE-SURF-03 | cockpit TUI over the same query layer: parity, `ServiceObjective` at the decision deadline and visible stale cuts | capability | WP-25 | BD-046 | withhold the TUI cockpit; qualified CLI and card views remain |
| M3 | GATE-FIELD-01 | FP-1 real-tenant `TwinCalibration` under its grant (OPEN-DATA-6): compartment, selective improvement on the prospective holdout, lifecycle and the `ModelConditional` ceiling | capability | WP-34 | BD-046 | KILL-FIELD-1 (public and fixture analogs remain). A leak also fires KILL-PROG-FIELD-CAL. |
| M3 | GATE-STUDY-01 | FP-2 prospective operator-executed study (OPEN-DATA-6, OPEN-STUDY-1) at its actual support, with recorded assignment and adherence, issuing a `CausalEvidenceCard` | capability | WP-34 | BD-046 | withhold the causal study claim; keep `ObservationalConcordance` / `SimulatorPairedContrast` (KILL-PROG-STUDY at its M4 trigger) |
| M3 | GATE-GYM-07 | integrated season: all twelve connected episodes under the §32.9 pass rule, including the bounded synthetic capital fixture | capability | WP-35 | BD-046 | withhold the season claim; the independently qualified M2 episodes remain |
| M3 | GATE-QUAL-02 | FP-3 held synthetic mix panel: the three §6.4 cases on independently checked functional cost and company cash | capability | WP-36 | BD-046 | withhold FP-3; ordinary lot qualification remains |
| M3 | GATE-GYM-08 | FP-6 protocol: licensed broker, `InferencePolicyArtifact` recording, trace replay, budgets, hidden-world canaries (PX-AGG-25) | capability | WP-37 | BD-046 | withhold model-in-loop evaluation; the compiled-policy interpreter remains (KILL-PROG-LIC applies) |
| M4 | GATE-SCOPE-01 | exact M4 crate (`fquarry-capital`, `fquarry-fa-bridge`, accounting pack) and verb allowlists | exit | WP-01 | BD-047 | date moves (KILL-SCOPE-1) |
| M4 | GATE-VERIFY-01 | every M4 stage receipt | exit | WP-06 | BD-047 | date moves |
| M4 | GATE-VERIFY-02 | lint: every M4 stage has a roster or OC calculation; every FACT anchored | exit | WP-06 | BD-047 | date moves |
| M4 | GATE-CAP-02 | dated cash, reserve scope and remedy mutation classes; own-transaction control and `DealCleanRoom` controls in the state OPEN-CAP-4 leaves (disabled `FQUARRY-REF-462` refusals by default; active isolation, withdrawal and disposal only when counsel admits the room) | exit | WP-27 | BD-047 | date moves |
| M4 | GATE-AUTH-06 | accountable sealed company disposition and reconciliation trace | exit | WP-27 | BD-047 | date moves on authority, integrity or reconciliation breach; narrow: independently verified desk tier on a company-only coverage shortfall |
| M4 | GATE-FA-01 | book admission: pin, spike, two held closes and release receipts (§39.7) | capability | WP-27 | BD-047 | KILL-PROG-FA |
| M4 | GATE-VERIFY-03 | the M4 FA book-admission stage on the pinned build | capability | WP-27 | BD-047 | KILL-PROG-FA |
| M4 | GATE-GYM-03 | admitted company or Franchise pricing or efficiency route: 0/59 per applicable exploit of PX-AGG-01..24 incl. PX-AGG-21 with matched controls | capability | WP-27 | BD-047 | withhold affected promotion |
| M4 | GATE-GYM-03 | FP-6 inference confirmation route: 0/59 per applicable exploit of PX-AGG-01..25, incl. the PX-AGG-25 canary on each enabled broker route | capability | WP-37 | BD-047 | withhold model-in-loop promotion; the interpreter remains |
| M4 | GATE-CAP-03 | FP-5 coupled capital portfolio and plant-topology synthesis on one cash ledger and a persistent regime path (KA-AGG-30), consuming §16.8 topology, sequence, screen/storage and water-complement receipts; feasible incumbent and bound on timeout | capability | WP-38 | BD-047 | withhold portfolio/topology promotion; keep single-case GATE-CAP-02 comparisons and the verified incumbent and bound (KILL-PROG-PORTFOLIO on its trigger) |
| M4 | GATE-PLANT-04 | FP-7 circular intake, treatment and qualified output: the three §6.4 cases with inbound custody, contamination, rejects, incidents, disposal, requalification and distinct cash flows | capability | WP-38 | BD-047 | withhold FP-7; recycled feed stays a substitution parameter |
| M4 | GATE-QUAL-02 | FP-3 on authorized local mix and performance data with held performance tests and a supported economic comparison | capability | WP-36 | BD-047 | withhold FP-3; ordinary lot qualification remains |
| M4 | GATE-GYM-08 | FP-6 confirmation: fresh paired inference, online agent vs compiled policy vs specialist baselines on matched opportunities, cost and deadlines, within the claim family, with the applicable GATE-GYM-03/04/05 and GATE-SEAL-02 receipts | capability | WP-37 | BD-047 | withhold model-in-loop promotion; the interpreter remains (KILL-PROG-LIC applies) |
| M4 | GATE-GYM-09 | fictional multi-firm research lane: adaptive rivals, isolated research receipts and authority, no route to tenant, commercial or training sinks | capability | WP-37 | BD-047 | withhold the research lane; the single-firm benchmark remains; publication follows ADJ-P-8 review and OPEN-PROG-1 |

<!-- GEN:GATE-MILESTONES -->

### 45.4 Milestone decision points

| At | Decision | Inputs | Default if no decision | Why |
|---|---|---|---|---|
| M0 | OPEN-LIC-1, OPEN-NAME-1 | owner | no Restricted-Party-hosted evaluation; keep `fquarry-` | The licence and executable identity constrain the first build. |
| M1 | continue or narrow the wedge (KILL-WEDGE-DISC); pivot only on KILL-GYM-7's own triggers | GATE-GYM-01/02 verdicts and the §32.10 triggers | one bounded redesign; on repeat discrimination failure retain verified reconciliation and assurance with the core trace | Failed discrimination leaves the independently proved operating trace as the basis for release. |
| M2 | admit each M2 capability on its own gates; counsel disposition (OPEN-PROG-1) | each capability's stage rows, OPEN-PROG-1 and the GATE-WALL-01 receipt | pricing stays Sim-only while counsel review is open (KILL-PROG-WALL) | A capability's evidence and counsel's release decision have different scopes. |
| M3 | tenant and operating-path decisions (OPEN-PROG-2); KILL-PROG-INVERSION check | the controlled grant, §24 metrology, GATE-ACCT-02, information trajectories and §32.10 | qualified Replay and public support; the pre-named workbench only if KILL-GYM-7 fires | Tenant rights and observation coverage govern Shadow; the pivot depends on the operating-path evidence. |
| M4 | company tier and FA book admission, decided separately; KILL-PROG-STUDY check | GATE-AUTH-06, GATE-CAP-02 and the §39.7 pin, spike, tenant-close and release receipts; the GATE-STUDY-01 M3 disposition (no prospective operator study at its information target by M4 fires KILL-PROG-STUDY, §42.2) | the verified desk scope if admitted; signed outbox and `NotBookedInFA` pending book qualification; real-world effect claims stay `Pending` without a qualified study | Synthetic authority can be qualified before a tenant book is reconciled, and the study kill has no other milestone check. |

## 46. Work packages

### 46.1 Rules

A work package (WP) has one accountable owner: the first crate or module listed. Where a WP integrates several
modules, the owner produces its receipt and the other crates supply stage evidence. Before dispatch, each WP's
handoff carries its dependencies, its §45.3 stage keys and its logged e2e entry points. Each WP ships with unit tests,
property and metamorphic tests where its layer calls for them (§40.4), and at least one logged e2e script
(ADR-VERIFY-05). Only a scoped independent `fquarry-verify` receipt qualifies a stage, and a fallback receipt
qualifies only its stated scope. Record each withheld stage's original verdict. *Why:* one accountable owner
keeps receipt collection and reruns actionable when several crates contribute.

### 46.2 Register

| WP | Scope | Crate / module | Depends on | Stages (§45.3) | Milestone |
|---|---|---|---|---|---|
| WP-01 | toolchain pin, target graph, crate and verb allowlists, registry generation | `xtask` | — | GATE-SCOPE-01 (each milestone; M0 in BD-067, M1 in BD-064), candidate graph and build for GATE-SUB-STABLE-01 and GATE-STACK-USE-01 | M0 |
| WP-02 | ids, units, time, exact money, refusal, contract types, `kernelctl` types (`KernelCtl`, determinism classes, RNG namespaces, `ExogenousDrawKey`; BD-004), the `registry` loader (BD-007), `NoClaimFlags`, e2e step-log helper (BD-017) | `fquarry-wire`, `fquarry-core` | WP-01 | GATE-CORE-01, GATE-CLAIM-01 (fixtures) | M0 |
| WP-03 | CAS, root-last append-only journal, witnesses, replay and independent witness controls | `fquarry-ledger`; `fquarry-wire::exchange` (§10.4) | WP-02 | GATE-LEDGER-01 (fixture), GATE-AUTH-04, GATE-LEDGER-03 (M0 fault matrix; M1 profiles) | M0; M1 |
| WP-04 | slim+process native intake: an ordinary verb through `Cx`, LabRuntime, timeout and reap, exact retry; subprocess supervision | `fquarry-runtime` | WP-02, WP-03 | INT-AS-001 (native intake, §35); GATE-SUB-STABLE-01 and GATE-STACK-USE-01 live admission (BD-066; WP-01 publishes the candidates) | M0 |
| WP-05 | sealer under its own OS principal; sealed seeds, truth, custody | `fquarry-sealer` | WP-03, WP-04; WP-07 for the robot-docs remedy route of 601 and 605 (§32.7) | GATE-SEAL-01 | M0 |
| WP-06 | bundles, registered stage rosters and designs, `GateVerdict`, independent verifier | `fquarry-verify` | WP-02, WP-03, WP-04 | GATE-VERIFY-01, -02, -03 (each milestone; M0 collection in BD-068, M1 in BD-065) | M0 |
| WP-07 | generated verbs, envelope, robot-docs, exit codes 0/2–9, CLI parity; the M0 read routes (§34.7) | `fquarry-cli` | WP-02; WP-03, WP-04 and WP-09 for the M0 read routes, the Sim exit examples and the forecast-lane registry; WP-06 for the stage receipt | GATE-SURF-01 (CLI), GATE-SURF-02 (fixture) | M0 |
| WP-08 | authorized Week-1 capture; ingest licence disposition, quarantine, MVC-0 corpus; bounded geo oracle case | `fquarry-ingest`, `fquarry-mirror`, `fquarry-core::data_contract` (BD-019); `fquarry-oracles` produces the geo case | WP-01; WP-03 for adoption of captured bytes; WP-06 for the GATE-DATA-02 and GATE-LIC-01 receipts | GATE-LIC-01, GATE-DATA-01/02/03, GATE-GEO-04 (M0 oracle artifact) | M0 (capture in week 1, audit in week 2) |
| WP-09 | Day-1 independently witnessed forecast roster and eligible registrations; exact-byte import; M1 monitor qualification | `fquarry-ledger::forecast_registry` | capture is independent of the build; WP-03 and WP-08 for import | GATE-FCST-01, GATE-FCST-03 (monitor), GATE-FCST-02 (M1) | M0; M1 |
| WP-10 | reference KA/KAT batteries and oracles: finance, FA pin, capital, deposit, blast, plant LP A–E, Tally, qualification, matdb, haul, dispatch, wall, market, logistics, twin | `fquarry-verify::known_answers` | WP-02, WP-06; WP-07 for the robot-docs remedy route of 701, 702 and 704 (BD-022, §21.6); WP-08 for the wall's ingest licence and confidentiality contracts (BD-022) and for the GATE-QUAL-01 DOT real-bytes fixtures (BD-019); lawful source bytes | every M0 fixture stage of §45.3 assigned to WP-10 | M0 |
| WP-11 | generic sealed-replay regression fixtures and the PX 0/20 control runner | `fquarry-verify` (moves to `fquarry-gym::exploits` at M1) | WP-05, WP-06 | GATE-GYM-03 (M0 regression) | M0 |
| WP-12 | aggdb loading, methods, specs and effective-dated qualification | `fquarry-materials` | WP-02, WP-08, WP-10; WP-13 and WP-28 for reclaimable custody and the §33 lot hold | GATE-MATDB-01 (M1 path or fixture fallback), GATE-VERIFY-03 (FrankenSim pin), GATE-QUAL-01 (M1), GATE-FSIM-DRIFT (monitor) | M1 |
| WP-13 | custody, nonlinear WLS, parcel transfer, `CustodyTransferEvent`, posting-noise refusal | `fquarry-tally` | WP-02, WP-03, WP-10 | GATE-TALLY-01 (M1), INT-NUM-001 (M1 WLS) | M1 |
| WP-14 | parcels, T0 slates, exact campaign LP with HiGHS oracle, H-B2-D feasible sets, deposit and blast normal paths, independent campaign-calendar replay (`fquarry-plant::campaign::calendar`, §22.4 `PhysicalCalendarReceipt`), bounded maintenance and fleet, measured CPU envelope | `fquarry-plant` | WP-10, WP-12, WP-13, WP-28 (the `--mandate` deposit and extract verbs commit under §33) | GATE-DEP-01, GATE-BLAST-01, GATE-PLANT-01 (M1), INT-NUM-001 (M1 LP), GATE-PLANT-02, GATE-MAINT-01 | M1 |
| WP-15 | reach, legal-payload routing, load reservation, dispatch fulfilment through the shared cell; bounded market candidate | `fquarry-market` | WP-10, WP-12, WP-13, WP-28 | GATE-HAUL-01 (runtime), GATE-HAUL-02 (driver-legal tours), GATE-DISP-01 (deployed), GATE-LEDGER-01 (deployed), GATE-DISP-02, GATE-MKT-01 (candidate), GATE-GEO-04 (consumer; WP-08 supplies the artifact) | M1 |
| WP-16 | Analog-Limestone-01 world in the sealer, incl. the keyed draw boundary (§13.4); Dispatch and Campaign seasons; indexed baselines; sealed confirmation; per-case PX; evidence pilot | `fquarry-gym` | WP-05, WP-11, WP-14, WP-15, WP-18; WP-07 for the gym verbs; WP-09 for the GATE-FCST-03 null family | GATE-GYM-02/03/05/06, GATE-DEC-01, GATE-GYM-04 (per request), GATE-SEAL-02 (hiding commitments; the sealer contributes) | M1 |
| WP-17 | compose and independently replay the signed six-link wedge | `fquarry-gym` (owner); `fquarry-cli`, `-runtime`, `-ledger`, `-sealer` and subsystem owners contribute | WP-06, WP-07, WP-13–WP-16, WP-28 | GATE-GYM-01, INT-AS-001 (wedge), GATE-SEAL-01 (M1 production path), GATE-LEDGER-02, GATE-CLAIM-01 (trace), GATE-ACCT-03 (WP-18 supplies FA parity) | M1 |
| WP-18 | native FA bridge spike with immutable `PostSlot` retry; pure-Rust in-gym fold with exact-cent parity on a held sample | `fquarry-runtime::fa_bridge` | WP-04, WP-10, WP-28 (the §25.4 `EconomicEvent` that the fold consumes); WP-07 for the §39.6 `acct` routes | GATE-FA-01 (M1), GATE-VERIFY-03 (FA stage); supply the FA parity witness to WP-17 for GATE-ACCT-03; `NotBookedInFA` in Sim | M1 |
| WP-19 | deployed CLI and fresh-agent usability | `fquarry-cli` | WP-07, WP-17; WP-16 for the M1 `decision inspect` route and WP-29 for the M1 `twin` routes that GATE-SURF-02 covers | GATE-ROBOT-01, GATE-SURF-02 (active routes), GATE-SURF-03 (cockpit v0) | M1 |
| WP-28 | shared-cell admission, pooled arbiter candidate and the minimum obligation pack | `fquarry-core::authz` (→ `fquarry-authz` at M2); `fquarry-ledger`; §23 predicates | WP-02, WP-03; WP-06 for the stage receipt; WP-07 for the M1 cell routes (§34.7) | GATE-AUTH-01, GATE-AUTH-02 (pooled only), GATE-AUTH-03 | M0–M1 |
| WP-29 | identity audit and world and proof controls on tabular evidence | `fquarry-market::public` (→ `fquarry-twin` at M2); `fquarry-ingest`; `fquarry-gym` | WP-08, WP-10; WP-16 for the world controls | GATE-TWIN-02, GATE-TWIN-07 (M1) | M1 |
| WP-20 | DFW tabular FA-5 and publisher reconciliation; geo only with a qualified use | `fquarry-twin`; `fquarry-geo` if both GATE-GEO-04 proofs and a qualified use exist | WP-08, WP-15, WP-29 | GATE-TWIN-03, -05, -07 (M2); GATE-TWIN-04 (M2) and GATE-TWIN-DEC-01 (register M2, claim M3) as separate capabilities | M2–M3 |
| WP-21 | FA-1 and FA-2 acceptance; Commercial season with bounds; rail and yard logistics; a T0-qualified manufactured-sand recipe with closed water and fines constraints in `fquarry-plant`; internal transfers through simulated settlement and elimination | `fquarry-logistics`, `fquarry-market::commercial`, `fquarry-plant`, `fquarry-gym` | WP-16, WP-18, WP-20, WP-24; WP-23 for any admitted T1 feature | GATE-MKT-01, GATE-MKT-02, GATE-LOGI-01, GATE-LOGI-02, GATE-MAINT-02 (if promoted), GATE-GYM-03 (M2), GATE-WASH-02 (M2 site water and wet recipe); compile separate FA-1 and FA-2 acceptance receipts from their qualified scopes | M2 |
| WP-22 | authz crate split, read-only field admission, MCP projection | `fquarry-authz`, `fquarry-field`, `fquarry-mcp` | WP-17, WP-19, WP-28 | GATE-AUTH-05, GATE-SURF-01/02 (MCP), GATE-VERIFY-03 (`fastmcp-rust`), GATE-AGENT-01 | M2 |
| WP-23 | optional FA-1 Whiten and screen promotion | `fquarry-plant::whiten`, `::screen` | WP-14, WP-16; the M1 GATE-PLANT-02 receipt | GATE-PLANT-03 (FA-1); T0 and feasible envelopes kept if withheld | M2 |
| WP-24 | unified DecisionCard, exact-Bayes EVSI, flip margins | `fquarry-decide` | WP-16, WP-18; the M1 GATE-DEC-01 receipt | card verbs under GATE-SURF-02; GATE-DEC-02 (FP-4 evidence portfolio); GATE-SURF-03 (cockpit cards); carries the GATE-DEC-01 receipt or the independently verified descriptive disposition | M2 |
| WP-25 | FA-3 wash plant and ponds; spatial FA-5; added obligation packs; read-only TUI; exploratory forecast cohort; optional 3D overlay | `fquarry-wash`, `fquarry-twin`, `fquarry-authz`, `fquarry-tui`, `fquarry-gym` | WP-09, WP-14, WP-20, WP-21, WP-22 (WP-21 for the `fquarry-plant::wash` module and the M2 site-water witness); admitted features of WP-23 only | GATE-TWIN-06, GATE-WASH-02 (FA-3 site water and wash closure), GATE-PLANT-03 (FA-3 fidelity), GATE-AUTH-03 (new packs), GATE-SURF-01/02 (TUI), GATE-SURF-03 (cockpit TUI), GATE-VERIFY-03 (`ftui`), GATE-FCST-04, GATE-DEP-02 | M3 |
| WP-26 | tenant-gated physical Shadow claim; held two-period close | `fquarry-field`, `fquarry-tally`, `fquarry-runtime::fa_bridge` | WP-13, WP-18, WP-22; approved tenant cuts | GATE-AUTH-05 (MVC-2 physical-claim controls), GATE-ACCT-02 | M2–M3 |
| WP-27 | FA-4 capital and company receipt; a distinct FA book admission | `fquarry-capital`, `fquarry-fa-bridge`, accounting pack | WP-18, WP-21, WP-24; WP-26's accounting receipt for book admission only | GATE-CAP-02, GATE-AUTH-06, GATE-FA-01 (book admission), GATE-VERIFY-03 (FA book pin), GATE-GYM-03 (M4) | M4 |
| WP-30 | vertical slices INT-SLICE-001…005 (§6.5), each run on every verification-runner build from M0 | `xtask slices` (runner); each crate on a slice contributes; `fquarry-verify` checks | WP-02, WP-03, WP-06, WP-07, WP-08, WP-10, WP-11; WP-14, WP-16, WP-17 for the M1 slices | INT-SLICE-001…005 (M0), INT-SLICE-002, -004, -005 (M1) | M0–M1 |
| WP-31 | operator data-access program (§6.5): data inventory, schema maps, minimum viable export, grant template and governance package; partner review by M2; the owner makes all contact | `docs/partner/` (evidence lead); `fquarry-ingest::dialects` schema maps | WP-08 | none: a program deliverable, reported in the delivered-capability report (§45.1); its disposition feeds GATE-FIELD-01 M3 and OPEN-PROG-2 | M0–M2 |
| WP-32 | `PlanEvidenceBundle` (ADR-VERIFY-07): plan digest, full commit ids, reachable archives, blob digests, locks, feature unions, toolchains, research records; premise status per §40 | `fquarry-verify::plan_evidence` | WP-01, WP-06, WP-10 | GATE-VERIFY-04 | M0 |
| WP-33 | M2 operational loop: receivables, procurement and quality incidents on the common dated cash path | `fquarry-market::receivables`, `fquarry-plant::procurement`, `fquarry-materials::incidents` | WP-12, WP-15, WP-18, WP-21 | GATE-MKT-03, GATE-PROC-01, GATE-QUAL-03 | M2 |
| WP-34 | tenant calibration and study platform: `TwinCalibration` compartments, grant lifecycle, `CausalStudySpec`, `EvaluationDesign`, `CausalEvidenceCard` | `fquarry-field::calibration`, `fquarry-decide::study` | WP-16, WP-22, WP-24; scope-matched authority and field import receipts for each M3 stage | GATE-FIELD-01 (M2, M3), GATE-STUDY-01 (M2, M3) | M2–M3 |
| WP-35 | integrated acceptance season: twelve connected episodes (§6.4, §32) | `fquarry-gym::season` | WP-16, WP-21, WP-24, WP-33, WP-34; WP-25 for the M3 episodes | GATE-GYM-07 (M2, M3) | M2–M3 |
| WP-36 | downstream performance contracts (FP-3) | `fquarry-materials::downstream` | WP-12, WP-21; WP-26 and a grant for local data | GATE-QUAL-02 (M3, M4) | M3–M4 |
| WP-37 | model-in-loop evaluation (FP-6) and the fictional multi-firm research lane | `fquarry-gym::inference`, `fquarry-gym::research` | WP-16, WP-22, WP-35 | GATE-GYM-08 (M3, M4), GATE-GYM-03 (M4 inference route), GATE-GYM-09 (M4) | M3–M4 |
| WP-38 | capital portfolio, plant topology and circular materials (FP-5, FP-7) | `fquarry-capital::portfolio`, `fquarry-plant::topology`, `fquarry-plant::circular` | WP-25 and WP-33 for applicable domain receipts. WP-27 cash and reserve interfaces for GATE-CAP-03 only | GATE-CAP-03, GATE-PLANT-04 | M4 |

The synthetic company tier uses the in-gym fold and `NotBookedInFA` workpapers (ADJ-X7-2). Company scope requires
both synthetic exit gates. GATE-AUTH-06 may admit proved desk scope as specified in §45.3. Posted-book admission
requires WP-26's two held closes and the other §39.7 receipts (ADJ-X7-8).

WP-30 to WP-38 carry the external review's additions (ADJ-E1-47, ADJ-E1-49). The slices of WP-30 are capability
rows: a broken slice withholds its own claim and is repaired before the next build, but it never closes or blocks a
milestone. Their value is early integration evidence. WP-31 has no gate, because its product is a partner's informed
decision, which the plan cannot qualify. *Why:* without a standing path from source to cash, each subsystem can pass
its own gate while the whole remains unbuilt; without a data-access package, the tenant-dependent gates wait on a
conversation nobody prepared for.

### 46.3 Exit dependencies

Day-1 forecast registration (BD-048) and Week-1 public capture (the capture part of BD-018) start outside the build
chain, on Day 1 and in week 1, because their clocks cannot be bought back later (§6.2). BD-048 also writes
`registries/forecast_lanes.toml` (RL-AGG-01..05, §11.4) before the roster, because the roster binds its lanes.
BD-019 adopts the captured bytes into CAS once WP-03 exists, and BD-018 issues the GATE-DATA-02 Week-2 receipt
through BD-013. At M0, BD-001 scaffolds `xtask`, allowlist checks and the candidate graph/build for BD-066; BD-067
measures GATE-SCOPE-01 on the finished M0 tree after all non-collector M0 exit producers finish; BD-068 then runs M0
whole-milestone GATE-VERIFY-01 collection under §41.2, independently verifying BD-067, every non-collector M0 exit
stage, the bootstrap logs/stages that preceded BD-013 (BD-001/003/004/005/006/008/017) and the standalone clock logs
(the BD-018 capture and BD-048), and recording cut-time optional dispositions without waiting for optional
qualification. The M0 bundle (BD-025) assembles those receipts without issuing a stage verdict itself.

**DESIGN.** The collection and assembly code, and every collector's and bundle's driver script, land before the scope
measurement freezes the cut. At M0 this is BD-068.01 (split from BD-068 in polishing), on which BD-067 depends; its
modes take the milestone as a parameter. At M1, BD-064 commits the M1 drivers before it measures. The collectors and
the bundle then add no source to the measured tree. A collector closes on its own signed collection receipt; the
milestone bundle's assembly check is the independent check of that receipt, because §41.2 excludes a collector's own
outputs from its input roster. If the assembler rejects the receipt, the exit holds and the collection reruns on the
same cut. *Why:* code committed after the measurement would change the tree that GATE-SCOPE-01 measured, and a
collector cannot verify its own output.

Within M1, WP-05 and WP-11 feed WP-16, together with materials (WP-12), Tally (WP-13), the T0 plant (WP-14), dispatch
(WP-15), the shared company cell (WP-28) and the FA spike (WP-18). WP-17 combines those paths with the CLI; WP-19
follows it. A milestone bundle never produces a stage receipt of its own milestone; it only assembles receipts that
concrete beads have already issued (ADJ-E1-37 → A01). At M1, BD-064 measures GATE-SCOPE-01 on the finished M1 tree and
depends on the non-collector producers of M1 exit evidence, including M0–M1 windows and WP-29. BD-065 then runs
GATE-VERIFY-01 collection and GATE-VERIFY-02 lint on the same release cut. Freeze unique registered stage keys. Verify
BD-064 and all non-collector exit receipts, including narrowed proofs. Record each optional stage's available
disposition or its outstanding producer at the cut. Neither collector waits for optional qualification. BD-044
assembles receipts against the full roster, including BD-065's two outputs, without issuing a stage verdict.
`plan_to_beads.py` fails on a bundle that names itself on a stage row of its own milestone, and on a missing path from
native intake (BD-010) to the ledger implementation (BD-008). *Why:* an aggregator that certifies its own completion
is a cycle, and a sound dependency manager would reject the handoff. The M2 epic split (BD-045) reads the M1
capability dispositions (WP-09/BD-050 for GATE-FCST-02; WP-08/BD-052 and WP-15/BD-053 for GATE-GEO-04; WP-30/BD-055
for the M1 slices; WP-19/BD-063 for cockpit v0) and the M0 WP-31 package (BD-056). Track the partner-review
disposition within the M2 epic. Record an absent review as pending. Tenant admission follows the grant and gate. A
critical path will be computed once durations and shared host limits (36 logical CPUs, 12 P + 24 E, shared; ADJ-X5-5)
are registered.

## 47. Bead table

The beads below are the plan's handoff to implementation agents. Each is converted with `br create` and linked with
`br dep add`. Bead bodies carry the WP's background, §45.3 stages and home acceptance criteria with their arithmetic.
For table-defined gates, extract the matching stage row with adjacent acceptance prose, rosters and controls. Verify
generated bodies for a §32.9 gym row and a §34.8 surface row. *Why:* each agent needs the complete acceptance contract
at dispatch. Every bead's "Done when" includes its tests and logged proof (L5). Exit-stage producers cite their
independent pass or admitted fallback receipt. Capability and monitor producers cite each independently recorded
disposition, including Pending, Ineligible or Fail where applicable. Admission requires a qualifying receipt.
Bootstrap beads that precede BD-017 or BD-013 use a preregistered standalone JSONL smoke log with §40.3 fields. So do
the two standalone clock beads, the BD-018 capture and BD-048. The verifier checks those logs once available, with no
early milestone or gate credit. Every other bead closes on a BD-013 receipt (L5). BD-002, BD-007, BD-010, BD-011 and
BD-066 neither precede BD-013 nor depend on it, so they may land code and tests first and close once BD-013 has issued
their receipt. A `BD-013` entry in the column below is such a verification edge. In a package that WP-06 itself
depends on (WP-02 to WP-04), the edge is named after the semicolon and induces no work-package edge; so is BD-002's
edge from WP-01 to BD-017's step-log library in WP-02. The same holds for edges whose work-package edge would close a
cycle: BD-014's edges to the roster producers BD-021, BD-022 and BD-023 (WP-10 and WP-11 depend on WP-06), and the
edges from BD-019 and BD-020 to BD-024's renderer and lane route (WP-07 depends on WP-09, which depends on WP-08).
Each is still a dependency in the workspace. *Why:* a bead that cannot reach the verifier would otherwise
close on its producer's own check, which is `PassSelfVerified` and never closes a bead. The bodies are generated:
`planning/tools/plan_to_beads.py` builds them from §45.3, §46.2, this table and each gate's home section, and fails on
an unknown id, a dangling dependency, a cycle, a bead with two work-package owners or a cycle among work packages;
`planning/tools/apply_beads.py` creates them with `br` and records the BD-nnn to br id map. BD-021's fifteen M0
batteries are independent fixtures, so the generator emits one child bead per stage row (BD-021.01 … BD-021.15). The
parent closes after its children. A dependency on BD-021 points at the child of the same gate family when one exists,
so BD-034 waits only on the GATE-HAUL-01 battery. The only sibling edge is INT-NUM-001, which compares the LP and WLS
kernels of two siblings. Why: fifteen unrelated batteries in one bead would serialize parallel work on one agent, and
would make every consumer wait for all fifteen. In polishing, the batteries that hold no money fixture (GATE-BLAST-01,
GATE-QUAL-01, GATE-MATDB-01, GATE-HAUL-01) dropped BD-005. The GATE-MATDB-01 battery also waits on BD-015's pinned
build (§37.7), and the GATE-QUAL-01 battery on BD-019's CAS adoption of its DOT real bytes (§18.8).

Polishing (`planning/review/BEADS_R1_*`) split BD-001, BD-018, BD-019, BD-024, BD-027, BD-030, BD-033, BD-035, BD-037,
BD-041, BD-042, BD-043, BD-049, BD-051, BD-059 and BD-068 into child beads with external refs `BD-nnn.01` … and the
`polish-split` label. Each parent waits on its children and keeps the integration criteria and the stage receipts it
issues, except that an exit parent never waits on a capability child (§46.3): BD-035.01 and BD-035.02 depend on
BD-035, and BD-049 reads BD-049.02's recorded disposition at its cut. A dependency on a split parent may point at the
child that needs it, as for BD-021. The children are not rows of this table. Two of their edges have no row to carry
them. BD-067 depends on BD-068.01, the collection and assembly code (§46.3). BD-033's GATE-PLANT-02 child waits on
BD-036's sealed world.

The reality check of 2026-12-22 (`planning/review/REALITY_CHECK_2026-12-22.md`, log in
`planning/review/BEADS_R4.md`) also split BD-006, BD-008, BD-032 and BD-055, and added children to BD-001, BD-018,
BD-019, BD-027 and BD-068. The new children either hold work that can start now and was hidden behind a parent's
receipt (BD-006.01, BD-008.01), hold a library that a consumer needs without its verb (BD-027.03, BD-032.01), or
come from running real files (BD-019.04 to BD-019.08). BD-055.01 is the first quarry run and issues no receipt.
BD-035.03 holds the trip model, which BD-035, BD-037.02 and BD-041 need and which sat in the capability child BD-035.01,
where §46.3 lets no exit bead wait for it.
Ambition rounds 4 and 5 of the same check added four children, each from a failure found in the code or the beads:
BD-048.01 (outside time proof, daily manifest and witness service), BD-019.09 (what withheld cells and missing meters
still give away), BD-010.01 (every schedule of the intake program) and BD-037.03 (a ceiling no policy can beat).
None of them lengthens the longest chain to M0 exit, the wedge or M1 exit.
BD-012, BD-019.02 and BD-022 run BD-024.03's `robot-docs refusal` route in their scripts without waiting for its
receipt. The route is on `main`, and BD-068 waits for all four, so the M0 exit is unchanged. *Why:* the longest
serial chain sets the calendar, and an edge that carries no code or data only lengthens it.

| Bead | Title | Depends on | Done when |
|---|---|---|---|
| BD-001 | Toolchain, target graph, crate and verb allowlists | — | `xtask` allowlist, `CleanBuildManifest` and `.github/workflows` tooling with standalone §36.7 GATE-SCOPE-01 control fixtures (1/1 positive, 12/12 negatives, incl. the 13th-main-crate negative at the M1 ceiling; checked by `fquarry-verify` in BD-067/BD-068); the candidate graph and build that BD-066 admits for GATE-SUB-STABLE-01 and GATE-STACK-USE-01 |
| BD-002 | `registries/verbs.toml` and generated CLI verb table | BD-001; BD-017's step-log library for its e2e log | regeneration is byte-stable; an unknown verb exits 2 with FQUARRY-REF-492; the M0 verb roster of §34.7 is registered in `registries/scope.toml` |
| BD-003 | `fquarry-wire` envelope, `NoClaimFlags` (five permanent + one provisional, all false-only) | BD-001 | the flags are zero-sized and cannot be set true; envelope fixture 9/9 exit classes |
| BD-004 | `fquarry-core::units`, `time`, `ids` and the `kernelctl` types: wet/dry, short ton/tonne, FOB/delivered bases | BD-003, BD-005, BD-017 | property tests cover round trips; GATE-CORE-01 incl. 24 + 1 = 25 st; the §13.4 `kernelctl` types exist with canonical encoding |
| BD-005 | `fquarry-core::money`: exact rational `UnitRate`, cents, rounding policy | BD-003 | KAT-AGG-04 exact chain −$12,510.59 and literal −$12,510.46 both reproduce |
| BD-006 | `fquarry-core::contract`: Claim, measurand, absence, authority types | BD-004 | GATE-CLAIM-01 world × family × absence matrix; counted-population controls (two 25-st tickets = 50 st, a linked 23-st revision = 48 st, the 73-st double count refused), revision and unresolved-alias controls |
| BD-007 | `fquarry-core::refusal` codes and next-command hints; the `fquarry-core::registry` loader | BD-006 | every registered FQUARRY-REF code has a fixture with its exit code |
| BD-008 | `fquarry-ledger` journal, CAS and domain effect keys | BD-006 | GATE-LEDGER-01 fixture: one business effect through interruption and retry |
| BD-009 | Witness and replay | BD-008, BD-007 (its generated refusal constants); closes on a BD-013 receipt | GATE-AUTH-04: independent roster, terminal/time and resolver negatives; scoped replay; the §13.4 read-cut evidence and G-READ-CUT-1 guard with the 238 stale-head control |
| BD-010 | Native intake through an ordinary `Cx` command | BD-003, BD-008, BD-017, BD-002, BD-007 | INT-AS-001 native and LabRuntime evidence: root-last, one durable event through exact retry (§35) |
| BD-011 | Subprocess supervision, budgets and cancellation | BD-010 | INT-AS-001 native timeout and reap; proven pre-commit abort distinguished from post-commit unknown and recovery (§§12, 35) |
| BD-012 | Sealer under its dedicated OS principal | BD-009, BD-010, BD-011 | GATE-SEAL-01 positive replay and denied-read under the actual Linux UID and macOS daemon layouts |
| BD-013 | `fquarry-verify` bundle format, trust root and registered rosters | BD-008 | GATE-VERIFY-01 on a toy gate as a different OS user, incl. omitted, reordered and duplicate-step negatives |
| BD-014 | Stage designs and operating-characteristic scripts (`tools/oc/`) | BD-013; BD-021, BD-022 and BD-023 (their registered rosters, which the M0 lint checks) | GATE-VERIFY-02 M0 lint: every M0 stage has a roster or a registered design, and every later §45.3 stage key is registered with its producer and the milestone at which its design is fixed |
| BD-015 | Pin-build conformance harness for FA, FrankenSim and suite | BD-013, BD-011 | `UNPINNED` builds marked ineligible; pinned build digests recorded (GATE-VERIFY-03) |
| BD-016 | FA pin fixtures | BD-015 | the §39.7 pin roster, incl. the KAT-AGG-19 local roster half, passes or §45.3 records the failed pin and independently qualified workpaper scope; the KAT-AGG-19 native half is recorded `Ineligible` at `455fd0fd` |
| BD-017 | e2e logging library: one JSONL record per step | BD-003 | every e2e step writes one envelope-conformant JSONL record with a sequence number and a hash link to the previous record; a gap, reorder or duplicate is detected offline, and BD-013's verifier fails such a bundle with exit 8 |
| BD-018 | Week-1 priority capture and corpus receipt | BD-013 for the Week-2 receipt; the Week-1 capture itself needs none to start (its polish child), and BD-019 adopts the bytes into CAS | GATE-DATA-02 Week-2 audit: each endpoint has its own status and receipt, with no silent stand-in |
| BD-019 | Ingest, licence disposition, quarantine and MVC-0 | BD-008, BD-018, BD-007, BD-013; BD-024 for the envelope renderer of its §38.6 routes and the robot-docs remedy route of 701, 702 and 704 (§21.6) | GATE-LIC-01, GATE-DATA-01, GATE-DATA-03: disjoint ancestors, zero drop; captured bytes adopted into CAS; the `fquarry-core::data_contract` S0 schemas (§36.4) |
| BD-020 | Import and verify the Day-1 forecast tape | BD-048, BD-009, BD-019; BD-024 for the `forecast lanes` remedy route | the signed source and witness manifest imported byte for byte; GATE-FCST-01 roster, chronology and disposition controls (1/1 positive, 7/7 negatives refused or withheld; a missing original tape keeps the M0 exit open); GATE-FCST-03 monitor live |
| BD-021 | M0 KA/KAT reference batteries and oracles | BD-005, BD-006, BD-007, BD-013; approved source cuts | every WP-10 M0 stage except the FA pin (BD-016) and the wall (BD-022), each with independently derived expected values and a recorded run |
| BD-022 | Competition-wall boundary fixtures | BD-006, BD-013, BD-019 | GATE-WALL-01 16/16 |
| BD-023 | PX harness and the first 20 planted exploits with positive controls | BD-012, BD-013, BD-005 | GATE-GYM-03 M0: 0/20 with every positive control firing |
| BD-024 | CLI forms, M0 read routes and remedy validation | BD-002, BD-007, BD-009, BD-010, BD-013, BD-048 | the M0 read routes that the §§8.6, 9.6 and 13.6 refusal tables name (`claim`, `unit explain`, `time cut`, `ledger`) and `forecast lanes [--show-power]` over BD-048's `registries/forecast_lanes.toml`, each reachable from its remedy (INV-SURF-11); GATE-SURF-01 (CLI); GATE-SURF-02 (9/9 exits, false-only flags, 3/3 malformed envelopes, exact decimal-string round trips, negative decoder controls) |
| BD-025 | M0 milestone bundle | BD-067, BD-068 and other producers on M0 `exit` rows of §45.3 | assembles the signed exit-stage receipts already issued, incl. BD-067's GATE-SCOPE-01 and BD-068's GATE-VERIFY-01 receipts, and the delivered-capability report (§45.1, §6.6); produces no stage receipt itself |
| BD-026 | M1 loader on the two-pack aggdb bundle | BD-015, BD-019, BD-021 | GATE-MATDB-01 local parity or the admitted fixed-fixture fallback; GATE-VERIFY-03 FrankenSim pin; upstream admission recorded separately; GATE-FSIM-DRIFT monitor live |
| BD-027 | Material methods, specs, qualification and approvals | BD-026, BD-021, BD-028, BD-049 | GATE-QUAL-01 at the applicable approval cut; TxDOT 57/50/54 of 65 and the required negative controls |
| BD-028 | `fquarry-tally` custody and `CustodyTransferEvent` | BD-008, BD-004, BD-002, BD-007, BD-013 | paired (wet_st, dry_st) on every transfer; each event carries its §33 `EffectTransitionKey`, so one reservation accepts distinct partials (35 + 25 dry st) and rejects a replayed one; `CustodyBinProjection` exposes ordered intra-window unload and reclaim |
| BD-029 | Nonlinear WLS with full covariance and I ≥ 0 | BD-028, BD-021, BD-014 | GATE-TALLY-01 M1: coverage and power controls, dead-detector negative, no plugs; INT-NUM-001 WLS parity against the pinned SciPy oracle |
| BD-030 | `fquarry-plant` parcels, T0 slates, deposit and blast normal paths | BD-027, BD-028, BD-021, BD-049 | mass conservation on dry solids and water (INV-P9); GATE-DEP-01 and GATE-BLAST-01 on the M1 path |
| BD-031 | Exact campaign LP with HiGHS oracle and degenerate-dual reporting | BD-030, BD-021, BD-027, BD-032 | GATE-PLANT-01 M1: Cases D and E, one-sided duals at degeneracy, overflow and open-wash negatives; sensitivities certified from `ExactCampaignLpWitness` before `Money` quantization (FA-3: $428/h and $3.20/m³, where cent-derived differences would give $430/h and $0/m³); INT-NUM-001 LP kernel parity against HiGHS; the independent campaign-calendar replay issues the §22.4 `PhysicalCalendarReceipt` |
| BD-032 | H-B2-D feasible sets with typed refusal and evidence purchase | BD-030, BD-021 (its GATE-PLANT-01 battery), BD-029 and BD-027 (the `tally` and `quality` kinds of `evidence rank-measurements`, §16.7) | refusal fires on out-of-support requests |
| BD-033 | T0 qualification, maintenance and tier microbenchmark | BD-031, BD-032, BD-049, BD-027; BD-036's sealed Analog-Limestone-01 world for the 200 held GATE-PLANT-02 episodes (a stage input carried by the polish child, not a work-package edge) | GATE-PLANT-02 held predictive coverage and host CPU envelope; GATE-MAINT-01 normal flow with atomic, exact replay |
| BD-034 | Reach and legal-payload routing | BD-021, BD-002, BD-007, BD-024 (the robot-docs remedy route of 206 and 207 until GATE-GEO-04 admits the `geo` routes, §10.6) | GATE-HAUL-01 on the runtime path: FHWA table parity in both rounding directions and the consecutive-tandem predicates |
| BD-035 | Reserve and fulfil through the shared cell | BD-027, BD-028, BD-034, BD-049, BD-061, BD-021, BD-002, BD-007, BD-022 | Consume the §20.4 driver-aware `TourCertificate` on the deployed path (GATE-HAUL-02 deployed stage). GATE-DISP-01 and GATE-LEDGER-01 deployed stages even on FIFO; GATE-DISP-02 and GATE-MKT-01 for candidate claims only |
| BD-036 | `fquarry-gym` Analog-Limestone-01 world in the sealer | BD-012, BD-030, BD-024, BD-026 (the `fs-rand` Philox lift, §37.4) | world generated inside the sealer; seeds never exposed; the keyed draw boundary validates the RNG namespace and pins the `fs-rand` Philox key/counter mapping (§13.4, §37.4) |
| BD-037 | Dispatch and Campaign seasons and the baseline slate | BD-033, BD-035, BD-036, BD-042, BD-060, BD-020 | GATE-GYM-02 at the actual request index or independently witnessed reconciliation and assurance after the registered redesign; GATE-GYM-04 on any promoted request |
| BD-038 | Wedge PX qualification per applicable case | BD-023, BD-037, BD-060 | GATE-GYM-03 M1: 0/59 independently generated trials per applicable case of PX-AGG-01..24 (PX-AGG-21: a pure price transfer earns zero efficiency credit while the matched resource-saving control stays positive; PX-AGG-24 on the admitted commitment scheme), with positive controls and foil dispositions |
| BD-039 | Detector and null calibration arms | BD-037, BD-020 | GATE-GYM-05 |
| BD-040 | Stratified evidence purchase and compatible worlds | BD-037, BD-032 | GATE-GYM-06 and GATE-DEC-01 on the same held ten-card cohort with positive and ambiguous strata |
| BD-041 | Signed wedge trace and independent replay | BD-013, BD-024, BD-029, BD-037, BD-049, BD-060, BD-061, BD-036 | GATE-GYM-01 six links with the qualified tour; INT-AS-001 on the wedge; GATE-SEAL-01 M1 production path; GATE-LEDGER-02 incl. stable paired innovations and the changed-opportunity control; GATE-CLAIM-01 audit of the trace; witnessed terminal cut and target replay |
| BD-042 | Native FA spike and pure-Rust fold | BD-005, BD-016, BD-011, BD-021 (its GATE-ACCT-01 battery), BD-049 (`EconomicEvent`), BD-024 (the renderer for its `acct` routes) | GATE-FA-01 restart and recovery, KAT-AGG-19 local roster half on the runtime command, GATE-VERIFY-03 M1 pin, and exact-cent held fold parity; for withheld paths record the §45.3 scoped workpaper proof and whether fold promotion remains held |
| BD-043 | Fresh-agent sessions | BD-024, BD-041, BD-059, BD-040 (the M1 `decision inspect` route) and BD-051 (the M1 `twin` routes that GATE-SURF-02 covers) | GATE-ROBOT-01 ≥ 18/20 in each of three sessions, every critical task, zero boundary breaches; GATE-SURF-02 on active routes |
| BD-044 | M1 milestone bundle | BD-025, BD-064, BD-065 and other producers on `exit` rows claimed at M1 (M1 and M0–M1) | assembles the signed exit-stage receipts already issued, incl. BD-064's GATE-SCOPE-01 and BD-065's GATE-VERIFY-01/02 receipts, and the delivered-capability report (§45.1, §6.6); produces no stage receipt itself |
| BD-045 | M2 epic: tabular FA-5, FA-1/FA-2, Commercial, field, MCP, DecisionCards, operating loop, FP-1/2/4 and the integrated season | BD-044, BD-050, BD-052, BD-053, BD-055, BD-056, BD-063 | split all M2 rows, including WP-01, WP-06 and the eligible part of WP-26 into stage beads with separately scoped admissions (§45). FA-1 acceptance cites the T0 recipe proof without depending on optional T1; FA-2 cites §22.8 rail/yard and transfer receipts. The split reads the M1 capability dispositions (GATE-FCST-02 via BD-050, GATE-GEO-04 via BD-052 and BD-053, the M1 slices via BD-055 and cockpit v0 via BD-063) and tracks the WP-31/BD-056 partner-review disposition (recording an absent review as pending by M2): an independent disposition, with only qualified scope routed to the dependent capability |
| BD-046 | M3 epic: FA-3, spatial FA-5, obligations, TUI, conditional Shadow evidence | BD-045 | split all M3 rows including WP-01, WP-06 and WP-20's GATE-TWIN-DEC-01; keep FA-3 water closure, FA-3 fidelity, field physics and two-period accounting dispositions separate |
| BD-047 | M4 epic: company tier, capital and scoped FA book admission | BD-046 | split all M4 rows including WP-01 and WP-06; qualify only admitted scopes; posted-book scope requires WP-26's two-period receipt |
| BD-048 | Launch the Day-1 witnessed forecast roster | — | GATE-FCST-01 Day-1 phase: an independent cut and roster, and eligible commitments or source dispositions, recorded before outcomes exist (§11) |
| BD-049 | Shared cell and minimum obligation admission | BD-006, BD-008, BD-009, BD-007, BD-013, BD-014, BD-024 (the renderer for its M1 cell routes) | GATE-AUTH-01 and GATE-AUTH-03 controls; GATE-AUTH-02 by stratum for pooled claims, else a verified disjoint or parent lane |
| BD-050 | M1 forecast-monitor qualification | BD-020 | GATE-FCST-02 with reserved lifetime calibration, registered blocks, the exact comparator and registered omission controls; descriptive monitoring on failure |
| BD-051 | M1 public identity and world controls | BD-019, BD-021, BD-036 | GATE-TWIN-02 recall and reviewed links; GATE-TWIN-07 M1 controls |
| BD-052 | Bounded geo oracle case | BD-019 | GATE-GEO-04 M0 artifact: 1/1 positive and 4/4 artifact negatives |
| BD-053 | Bounded geo artifact on the ordinary routing consumer | BD-052, BD-034 | GATE-GEO-04 M1 readback: positive, `UnknownUnchecked` block and 2/2 operand mismatches; record KILL-GEO-1 if held |
| BD-054 | M0 vertical slices on the verification runner | BD-006, BD-008, BD-013, BD-017, BD-019, BD-021, BD-023, BD-024 | INT-SLICE-001…005 each run on every runner build. For INT-SLICE-005 use the M0 regression harness and two fixed policies on one sealed opportunity. Verify both arms and the paired disposition independently as a protocol fixture. |
| BD-055 | M1 vertical slices on the wedge | BD-054, BD-033, BD-040, BD-041 | INT-SLICE-002 with the wedge plant, INT-SLICE-004 live and INT-SLICE-005 (sealed paired trial → confirmation receipt → independent verification), each with its recorded disposition |
| BD-056 | Operator data-access package (WP-31) | BD-019 | M0 package reviewed by the evidence lead: data inventory, dialect/join-key map, minimum viable export, grant template, governance and first decision. BD-045 records the partner review or its absence by M2. The owner makes every contact. |
| BD-057 | `PlanEvidenceBundle` and clean-host reproduction | BD-001, BD-013, BD-016, BD-021 | GATE-VERIFY-04: every pin resolved, all 15 BD-021 M0 batteries rerun against their registered expected values (KA-AGG-01..08, 10, 12..16, 18, 21, 38; KAT-AGG-01..15, 18; and the non-KA cases of §45.3's row), BD-016 GATE-FA-01 (KAT-AGG-16 and KAT-AGG-19 local half / native `Ineligible`) run and disposition reproduced, every premise tagged with its `EvidenceStatus`; 3/3 mutated controls (substituted HEAD, missing archive, altered untracked generated compile input) fail |
| BD-058 | Storage durability fault matrix | BD-008, BD-009 | GATE-LEDGER-03 M0: barrier faults, failed flush and ENOSPC, witnessed clean-host restore and exact retry, original and revised replay, bounded decoding and event-progress controls |
| BD-059 | Durability profiles, checkpoint and retirement | BD-058, BD-009, BD-008; closes on a BD-013 receipt | GATE-LEDGER-03 M1: macOS and Linux `StorageDurabilityProfile`s, checkpoint and pinned-root GC with active old cuts, authorized payload retirement, read freshness, burst and interrupted-import controls on a ledger-level fixture import |
| BD-060 | Hiding commitments and authorized openings | BD-012, BD-023, BD-036 | GATE-SEAL-02: domain-separated randomized commitments, the PX-AGG-24 dictionary attack refused incl. the unequal-length pair, protected CAS projections and authorized openings on Linux and macOS |
| BD-061 | Driver-legal tour certificates | BD-034 | GATE-HAUL-02: issue the KA-AGG-22 tour certificate with vehicle, route, return, driver duty state, qualification and dated applicability on the runtime route path, with its negatives; BD-035 carries the deployed stage |
| BD-062 | Independent accounting classification oracle | BD-041, BD-042, BD-021 | GATE-ACCT-03: the independent oracle classifies the signed event roster from original evidence. Run the entity/period, unresolved-policy and wrong-but-balanced KAT-AGG-17 controls against the §25.8 oracle and scoped FA parity witness. |
| BD-063 | Cockpit v0 | BD-024, BD-041, BD-059 | GATE-SURF-03 M1 (§34.8): seven measured workloads (restore/replay and storage growth on BD-059's qualified checkpoint and restore path), burst/reconnect and freshness controls, 2/2 on-time useful completions and zero escapes. On the paired job show 60 → 70 dry st served and +$20 contribution. |
| BD-064 | M1 scope measurement | BD-025 and other producers on `exit` rows claimed at M1, except BD-044 and BD-065 | GATE-SCOPE-01 M1 on the finished tree: 12 main plus `xtask`, ≤ 2 ingest, the 13th-main-crate negative and no `.github/workflows` path |
| BD-066 | Live stack admission | BD-001, BD-010, BD-011 | GATE-SUB-STABLE-01 (thin slim+process stable on both targets, or the recorded ADJ-P-2 fallback) and GATE-STACK-USE-01 (Consume rows admitted) checked against the matching INT-AS-001 native witness, not against the candidate build alone |
| BD-065 | M1 receipt collection and design lint | BD-064 and non-collector producers on `exit` rows claimed at M1 | GATE-VERIFY-01 input roster reconciled under §41.2 (duplicate LP receipt cannot fill the WLS slot). GATE-VERIFY-02 checks M1 and registered M2 designs, including anchors. Both outputs go to BD-044. |
| BD-067 | M0 scope measurement | non-collector producers on M0 `exit` rows of §45.3, and the collection and assembly code (§46.3) | GATE-SCOPE-01 M0 on the finished tree: 7 main plus `xtask`, ≤ 2 ingest, verb scope, `CleanBuildManifest`, no `.github/workflows` path, 1/1 positive, 12/12 §36.7 negatives and the duplicate-stage-id bundle control |
| BD-068 | M0 receipt collection | BD-067 and non-collector producers on M0 `exit` rows of §45.3 | GATE-VERIFY-01 M0 whole-milestone collection under §41.2: verify BD-067, all non-collector M0 exit receipts, the bootstrap logs/exit stages (BD-001/003/004/005/006/008/017) and the standalone clock logs (the BD-018 capture, BD-048), and record cut-time optional dispositions for BD-020/052/054 without waiting for optional qualification. Output goes to BD-025, whose assembly check is the independent check of this receipt. |

Each M2–M4 epic is split at the end of the previous milestone, using its §45.3 stage rows, the capability dispositions
of the previous milestone, and the runtime, power and compute measured by then. Each split keeps one exit bead that
depends on every required stage bead and closes on an independent milestone receipt. As at M1, the split's
GATE-SCOPE-01 measurement and GATE-VERIFY-01/02 collection go to dedicated collector beads, and the exit bead only
assembles their receipts (§46.3). Splitting earlier would mean
guessing study sizes that M1 measures.

```PART-REGISTERS
# P8 defines work packages and beads only; gates and kills it cites are defined in their sections.
```
