# BEADS R2 5b: the gym and the M1 wedge's back half

Round 2 polish under `planning/review/BEADS-POLISH-MO.md`, including its Round 2 focus. The batch has 12 beads:
BD-036, BD-037, BD-037.01, BD-037.02, BD-038, BD-039, BD-040, BD-041, BD-041.01, BD-041.02, BD-060 and BD-062.

Method:
- Each bead was read with `br show <id> --json` and edited by scripts in the scratch directory.
- Edits were written back with `br update --description-file`, `--acceptance-criteria "$(cat <file>)"` or
  `--add-acceptance`, always with `RUST_LOG=error` and `--lock-timeout 60000`.
- Every `>` quote line was machine-checked against the plan after I7, with 0 misses. One bead note had been
  formatted as a quote; BD-041 now shows it as plain text.
- Every old line that changed was diffed: each one was replaced by a corrected or extended line, and nothing was
  dropped.
- A re-fetch after writing matched the drafts byte for byte. All 12 beads are still `open`, their labels are
  unchanged, and no acceptance item was ticked.
- Reachability was rechecked on the live graph after the edits: every owner named below is reachable from each of
  its consumers. `br dep cycles` reports none.

## Per-bead changes

| bead | changes | one line | severity |
|---|---|---|---|
| BD-036 (`fq-vpw`) | correctness / self-containment / outline / tests | Adds the §47 done-when clause in full: "the keyed draw boundary validates the RNG namespace and pins the `fs-rand` Philox key/counter mapping (§13.4, §37.4)". `RngNamespaceKind` and `ExogenousDrawKey` are now marked as BD-004's `kernelctl` types, consumed here. The boundary sits over BD-026's lifted Philox leaf (`registries/lifts.toml`, the R2-5a note), with Philox parity vectors. This bead now owns §27.4 `AmbiguitySemantics` and `ReoptMode` (quoted; DESIGN). It persists them first, and BD-037.02, BD-040, BD-051.02 and BD-045.05 consume them. New unit tests and KATs. | major |
| BD-037 (`fq-ktb`) | self-containment / correctness | Adds an At a glance section (51.8k). Refreshes the stale §32.9 Seal quote (601, six channels, 6 × 20 = 120) and the Exploit-denominators quote (BD-023 freeze in BD-013's trust root, 608). | minor |
| BD-037.01 (`fq-gux`) | correctness / deps / self-containment | Adds edges to BD-020 (`SpendEntry`) and BD-035.01 (§24.4 `EvaluationDesign` and `EvaluationEvidence`); it reached neither owner before. Replaces "whichever of this bead and BD-050 lands first" with one owner, BD-020, for `ClaimFamilySpec`, matching R2-4, and names BD-020 for `SelectionCalibrationSupport` too. Refreshes the §32.7 601 row and the Seal excerpt. | major |
| BD-037.02 (`fq-vlk`) | correctness / self-containment | Corrects the owners of the season inputs. T0 slates are BD-030.03's, the LP BD-031's, custody BD-028's, and `AmbiguitySemantics` BD-036's. BD-029 was named, but it is neither consumed nor reachable; reconciled survey stock enters through BD-041. | minor |
| BD-038 (`fq-1an`) | correctness / self-containment / tests | Adds At a glance (50.2k). A disabled class now returns `FQUARRY-REF-608` (exit 8), with the matrix frozen in BD-013's trust root (I7 B2 #2; the M1 extension is DESIGN). PX-AGG-24's menu refusal is `FQUARRY-REF-239` and an invalid opening `FQUARRY-REF-233` (I7 D #1). PX-AGG-23 owners corrected from BD-028/BD-029 to BD-028 (exact custody) and BD-030.03 (`NumericalConservationAccount`), per §32.9 "check exact custody in §17". Quotes refreshed. | minor |
| BD-039 (`fq-9wx`) | correctness / self-containment / tests | `gym confirm plan`, the family ledger and the spend index now point to BD-037.01, not BD-037. The exact-binomial cutoff helper, which had two claimants (this bead and BD-050), now has BD-020 as its single owner, as R2-4 decided; the KATs (80 at α = 1/40, 76 at α = 1/120) stay as call-site checks. | minor |
| BD-040 (`fq-ah3`) | correctness / self-containment / tests | Adds At a glance (68.3k). Resolves the round-1 BD-006/BD-040 timing note. This bead is not the first consumer of the `DecisionCard` schema: BD-054's M0 static card is (§45.3, §6.5, App. B "one schema in `fquarry-core` from M0"), and BD-054 cannot reach BD-040. The schema and `EvidenceValueCriterion` therefore go to BD-006 (DESIGN, as in R2-3b PLAN-DEFECT 3), and this bead keeps `MeasurementOperationSpec` and `EvidencePortfolioPlan`. `AmbiguitySemantics` comes from BD-036. Unit-test item adjusted to match. Quotes refreshed. | major |
| BD-041 (`fq-c1m`) | self-containment / correctness / tests | Adds At a glance (71.8k) and a "Six-link ownership (polish R2)" table giving, for each link, its producing bead, hand-off type and graph path. Adds an acceptance item requiring the trace to record each link's producer and hand-off type. Seal and Exploit quotes refreshed, and a bead note no longer looks like plan text. | major |
| BD-041.01 (`fq-7ac`) | correctness / tests | The channel roster was marked DESIGN ("the plan does not enumerate the channels"); it is now FACT, because §32.9 names the six channels, 6 × 20 = 120 pairs. Records 601 as plan text (§32.9, §32.7). Updates the KAT and acceptance counts to 120 pairs per OS (the per-OS reading is DESIGN). Quote refreshed. | minor |
| BD-041.02 (`fq-tqy`) | self-containment | Names the owners: `ExogenousDrawKey` and `RngNamespaceKind` are BD-004's, the keyed draw boundary is BD-036's, and the Philox leaf is BD-026's. This bead only tests them. | minor |
| BD-060 (`fq-ts6`) | correctness | The refusal paragraph and steps 1 and 4 now use `FQUARRY-REF-239` (exit 8, §13.6) for the G-COMMITMENT-1 menu mismatch and for length-class overflow. They no longer say that no code exists. 233 stays for an invalid opening, and the I7 note is kept. | minor |
| BD-062 (`fq-hcx`) | self-containment | `acct close` and `acct verify` are registered by BD-042.02 (§39.6), reached through BD-042. This bead adds only the §25.7 oracle output to them, and owns the §25.4 oracle types that BD-046.03 later consumes. | minor |

E2e names were checked in all 12 beads: `tests/e2e/bd-<nnn>.sh` or `bd-<nnn>.<kk>.sh`. None needed renaming.

## Edges added (both from BD-037.01; `br dep cycles` clean after each)

1. **BD-037.01 → BD-020 (`fq-gux` → `fq-fys`).** §32.4 `ConfirmationAdmission.spend: SpendEntryRef // §11.4,
   indexed by ClaimFamilyId` and `Receipt.spend: SpendEntryRef`. §11.4 :1503–1504 puts `SpendEntry` in
   `fquarry-ledger::forecast_registry`, which BD-020 builds. R2-4 proposed the same edge.
2. **BD-037.01 → BD-035.01 (`fq-gux` → `fq-jqz`).** §32.4 `ConfirmationRequest.evaluation: EvaluationDesign` and
   `Receipt.evaluation` / `evaluation_evidence: EvaluationEvidence // §24.4; variant equals evaluation
   (INV-STUDY-2)`. §24.4: "Shared evaluation types consumed at M1 (`EvaluationDesign`, `EvaluationEvidence` and
   `EstimandAdmission` …) live in `fquarry-core::contract`". BD-035.01 adds them there.

## GATE-GYM-01 six-link ownership (the specific ask)

Each link has one producing bead. Every producer is reachable from BD-041; paths were checked on the live graph.

| link (§6.2 :659–660) | producer | hand-off type | path from BD-041 |
|---|---|---|---|
| Tally reconciliation | BD-029 over BD-028 custody | §17.4 `ReconciliationReceipt` and BD-028's `ReclaimableInventoryView`, forwarded "to both campaign and dispatch" (§17.3) | direct; → BD-029 → BD-028 |
| T0 slate LP | BD-031 over BD-030.03 `JointSlate` (T0) | §16.4 `CampaignPlan` (`reclaim: Vec<ReclaimableInventoryViewRef>`), `CampaignDualCertificate` | → BD-037 → BD-037.02 → BD-033 → BD-033.01 → BD-031; → BD-041.02 → BD-036 → BD-030 → BD-030.03 |
| Load reservation | BD-035 through BD-049's shared cell | §20.4 `DispatchReservation` (`tour: TourCertificateRef` from BD-061, `lot_release` from BD-027, `route` from BD-034) | → BD-037 → BD-037.02 → BD-035; direct BD-049, BD-061 |
| Dispatch fulfilment | BD-035 (`dispatch fulfill`), with trip types from BD-035.01 | §20.4 `TripTrace` (`tour_checks`, `custody_transitions`) and §17 `CustodyTransferEvent` with its transition key | as above; → BD-037 → BD-037.01 → BD-035.01 |
| Receipt | BD-049.01 type, emitted on BD-035's fulfil path | §33.4 `DecisionReceipt` (DESIGN: the plan says only "receipt"; see PLAN-DEFECT 1) | → BD-049 → BD-049.01 |
| Independent verifier | BD-013 | §40.5 `VerifyBundle` → `GateVerdict` | direct |

BD-041 owns only the composition, the signature and freeze, the terminal-cut witness and the five stage receipts.
BD-035's note says the same.

## INV-P1 (sealer custody and denied-read witnesses)

No gap was found, and no change was needed beyond making BD-041.01's channel roster FACT. The witnesses are:
- **BD-036.** World and seeds generated inside the sealer; no seed accessor (the mining `seed_root()` defect fails
  the build); an agent-account read is denied, with FQUARRY-REF-604 (exit 7); an exposure scan finds a planted seed
  canary.
- **BD-037.01.** Panel assignment, release schedule and held outcomes stay in sealer custody.
- **BD-039 and BD-040.** Null and compatible worlds are drawn in the sealer.
- **BD-041.02.** Keys and draws stay in the sealer.
- **BD-060.** Randomizer and opening custody sit in `fquarry-sealer::open`/`::custody` under BD-012's principal, on
  both layouts.
- **BD-041.01.** The M1 production-path witness on Linux (separate uid, no shared group, 0700) and macOS (`launchd`
  daemon). It denies reads across process identities, file and IPC reach, inherited handles, diagnostics, logs and
  release projection, and covers 6 × 20 equivalent pairs plus a planted disclosure.

## PLAN-DEFECT

1. **The wedge's "receipt" link has no type.**
   - Evidence: §6.2 :659 lists "… dispatch fulfilment → receipt → independent verifier", and §45.2 :14229 has the
     same chain. §20.7 :5153 says only "Mandated Sim effects use the same admission path as §33". At least three
     receipt types could fill the link: §33.4 `DecisionReceipt` (:10668), §20.4 `DispatchEvaluationReceipt` and
     §32.4 `Receipt`.
   - Proposed fix: §6.2 reads "→ receipt (the §33.4 `DecisionReceipt` of the fulfil occurrence) →". BD-041 applies
     this as DESIGN.
2. **`AmbiguitySemantics` and `ReoptMode` have no owning bead or module.**
   - Evidence: they are defined at §27.4 :7989–7997. `TaskSpec` and `WorldSpec` bind them at M1 (§32.4 :9683,
     :9691), as does `WorldSeedSpec` (:9245). GATE-TWIN-07 M1 tests them (§45.3 :14353). §36.4 :11792–11795 names
     the owners of the core modules but not of these types. BD-040 claimed BD-037.02 as owner, BD-045.05 (M2) lists
     them in `fquarry-decide`, and neither is reachable from BD-051.02.
   - Proposed fix: add "BD-036 builds `AmbiguitySemantics` and `ReoptMode` in `fquarry-core::contract`" to the §36.4
     DESIGN paragraph. BD-036 applies this as DESIGN.
3. **`SelectionCalibrationSupport` has no owner.**
   - Evidence: it is defined at §11.4 :1537 and referenced by `CalibrationRecord.selection` (:1545) and §32.4
     `PromotionSupport.calibration` (:9727). The §11.4 :1503–1504 module list omits it. R2-4's PLAN-DEFECT 8 covered
     `ClaimFamilySpec`, the §11.7 specs and the cutoff helper, but not this type.
   - Proposed fix: add it to the §11.4 module list, owned by BD-020. BD-037.01 applies this as DESIGN, and a
     cross-batch note goes to BD-020.
4. **The disabled-class refusal is stated for M0 only.**
   - Evidence: §32.9 :10170–10171 says "BD-023 freezes each probe's M0 applicability … a disabled class returns
     `FQUARRY-REF-608` (exit 8)". For the M1 route (§45.3 :14335, BD-038), §32.9 says only "Freeze applicability by
     route and build".
   - Proposed fix: extend the sentence to "each route's applicability, at M0 by BD-023 and at M1+ by the qualifying
     bead". BD-038 applies 608 and the trust-root freeze at M1 as DESIGN.

Not counted, because it is already R2-3b PLAN-DEFECT 3: no M0 owner for the `DecisionCard` schema. This batch adds
two pieces of evidence. Appendix B :14780 says "one schema in `fquarry-core` from M0, GATE-DEC-01 at M1,
`fquarry-decide` at M2". The schema also carries `EvidenceValueCriterion` in its Evidence-cost group (§27.4), which
BD-054's static card needs at M0. BD-040 now names BD-006 as the owner.

## Cross-batch notes

- **BD-006 (`fq-b7q`).** Carry the §27.4 `DecisionCard` schema and `EvidenceValueCriterion` at M0, in
  `fquarry-core::contract` (§36.4 :11782–11783, App. B :14780). The current text defers the card to "M2, WP-24".
  BD-040 now consumes these types and does not define them; BD-054, BD-055 and BD-045.05 all reach BD-006.
- **BD-054 (`fq-82q`).** Once BD-006 lands the schema, the "owner open" note can name BD-006 and drop the `Pending`
  stand-in for INT-SLICE-004.
- **BD-020 (`fq-fys`).** Add the §11.4 `SelectionCalibrationSupport` to the "Shared forecast-registry types owned
  here" list. BD-037.01 (`PromotionSupport`), BD-050 (`CalibrationRecord.selection`), BD-045.01 and BD-046.01 consume
  it, and all of them reach BD-020. R2-4's `ClaimFamilySpec` and cutoff-helper assignment matches this batch.
- **BD-045.05 (`fq-ryn`, M2 `fquarry-decide`).** It lists `ReoptMode` and `AmbiguitySemantics` among its types. It
  should consume BD-036's definitions and serve them, not redefine them. It reaches BD-036.
- **BD-051.02 (`fq-95q`).** Cite BD-036 as the owner of `AmbiguitySemantics`; it reaches BD-036.
- **BD-046.03 (`fq-z3r`, M3).** It lists `AccountingPolicyOracle`, `AccountingQualificationResult` and the `acct` verbs. The
  oracle types are BD-062's and the verbs BD-042.02's, both reachable through BD-044. It should extend them and not
  re-add them.
- **BD-068.01 (`fq-ia2`).** The round-1 milestone-parameter note is outside this batch, and nothing here changes it.
- Checked and no longer needed: the e2e names of BD-049.01 and BD-035.01 are already `bd-049.01.sh` and
  `bd-035.01.sh`. BD-020 and BD-050 already carry R2-4's `ClaimFamilySpec` and helper ownership. BD-036 now names
  BD-026 for the Philox `LiftRecord`, as R2-5a asked.

BEADS R2 5b DONE beads=12 changed=12 split_children=0 edges_added=2 edges_removed=0 plan_defects=4
