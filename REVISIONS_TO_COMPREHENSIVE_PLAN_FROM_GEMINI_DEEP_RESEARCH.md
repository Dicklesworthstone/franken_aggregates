# Revisions to the Comprehensive Plan from the Gemini Deep Research (DR3)

Date: 2026-11-30. Source: `deep-research-results-gemini.md` (body lines 1–255), cited as `DR3:<line>`.
Vehicle: bead edits made with `br` only (append-only `--add-acceptance` / `--append-notes`, one new bead, two
blocking edges). Every edit is tagged `[DR3 2026-11-30]` in the bead text, so
`jq 'select(((.acceptance_criteria//"")+(.notes//""))|contains("[DR3 2026-11-30]"))' .beads/issues.jsonl` lists
them all.

## 1. How DR3 was treated

- DR3 is an **unverified owner document**, like DR1/DR2 (AGENTS.md; E018, E020). Its numbers enter beads only as
  `[U]` or HYPOTHESIS. No DR3 number became FACT, a point prior or an Appendix J row in this pass.
- One new bead, **BD-018.02** (`fq-vj5`), is the only route by which a DR3 claim becomes FACT. It holds 20
  load-bearing claims (R1–R20), each captured by `fquarry-mirror` under the non-agent account and dispositioned as
  Confirmed, Corrected, Contradicted, LowAuthorityClaim or Unresolved. Agents fetch nothing themselves.
- Every new acceptance criterion is a synthetic fixture with a hand-derived expected value plus a planted
  negative. None of them depends on a DR3 magnitude being true.
- **M0 scope is unchanged.** DR3 changes landed on unstarted M1 beads and on deferred M2–M4 beads, which their
  milestone splits may still re-scope. No new crates and no changes to the competition wall or to NONGOAL-1.

## 2. Bead changes

| Bead | Id | M | Change |
|---|---|---|---|
| BD-018.02 (new) | fq-vj5 | M1 | DR3 claim roster R1–R20: mirror capture, dispositions, arithmetic re-derivations, planted negatives, e2e `tests/e2e/bd-018.02.sh`. Depends on BD-018.01; blocks BD-045.07. |
| BD-030.01 | fq-uni | M1 | Lease covenants (DR3:156): `RenewalOption`, `ConsentClause`, `LeasePaymentCovenant {due, amount, cure_window}`; late payment past cure moves blocks to `ForfeitureRisk` (out of firm reserves, separate bridge line); four planted negatives. |
| BD-035.02 | fq-nkn | M1 | (a) Catchment radius negative (DR3:122): a 10-mi quarry on an 82-mi legal detour ($39.60/st) loses to a 40-mi interstate quarry ($27.60/st), and wins after the posting is lifted ($23.76/st). (b) Price-schedule revisions (Jan-1 letters, mid-year) apply only outside price-lock windows. (c) Wall control: a rival-capacity quote-engine feature refuses REF-701. |
| BD-035.01 | fq-jqz | M1 | Customer delay is its own measurand (DR3:110, :239), never netted into producer cash; KA $1,012.50 (10 mixers × 45 min × $2.25) and $360.00 (8 trucks × 0.5 h × $90). |
| BD-045.02 | fq-7t1 | M2 | (a) Price-cost lag control: 100,000 st locked backlog, 0.25 gal/st, +$2.63/gal ⇒ −$65,750 product contribution while the surcharged freight leg is unchanged. (b) Truck-fed yard never beats direct truck (property + KA $9.00 vs $12.00/st). (c) Buyer `MixQualification` and requalification lag (≥ 28 days); stickiness is a swept parameter. Note: value-in-use measurand as an M2 split candidate. |
| BD-045.07 | fq-cs7 | M2 | DR3 calibration moments (site-size tail, RMC/HMA/RAP coefficients, end-market shares, price-instrument mix, seasonality, lane costs) only via BD-018.02 dispositions; now blocked by BD-018.02. |
| BD-046.02 | fq-5kq | M3 | Candidate e-ticket transmission obligation pack (KY, SC), admitted only after R6 authentication; 10-minute boundary KA. |
| BD-047.01 | fq-f3b | M4 | (a) Post-acquisition price harmonization is a synergy, never standalone value; a naive $86.4M/yr "harmonize to heritage" uplift is refused; rival-removal uplift goes to counsel and is never priced. (b) Permit duration is a distribution; NPV is non-increasing in duration; a 3-yr slip at 8 % gives × 0.793832. |
| BD-047.04 | fq-0pq | M4 | Post-mining end uses as options net of ARO/bond and never booked before release; RAP spec cap as a hard constraint (250 st RAP, 237.5 st virgin displaced per 1,000 st); series-line availability = product (0.941094). Note: choke-feed is sensitivity only (NONGOAL-1). |
| Notes only | fq-0c6, fq-517, fq-m6n, fq-yvp, fq-vlk, fq-o2u, fq-zol, fq-9v7 | — | BD-021.01 (DR3 depletion error recorded), BD-028 (keep e-ticket receipt time separate), BD-049.03 (silica leads for OPEN-OBL-1), BD-050 (IIJA expiry as a future-roster regime variable; Day-1 roster untouched), BD-037.02 (seasonal amplitude source label), BD-027.02 (approval ≠ buyer substitution), BD-034 (route check feeds the radius negative), BD-018 (pointer to BD-018.02). |

## 3. DR3 points the plan already covers (no change)

Gross vs freight-adjusted revenue: KAT-AGG-01 presentations, App. J E467/E1000. Percentage depletion with its
cap: KAT-AGG-07. Quote acceptance vs price-lock, escalation and fuel surcharge: ADR-MKT-03. Legal-route
catchment: H-B4-A DOWNGRADE. Second-shift expansion: KA-AGG-04. Bridge formula and payload: BD-034, BD-021.09.
Rail vs truck landed cost: KA-AGG-06. Internal-transfer invariance: KAT-AGG-11, KA-AGG-08. Fragmentation imaging:
BD-030.02. DOT approved-source lists: BD-027.02. Portable-plant jurisdiction: §23. Vulcan tons, ASP and leased
share: App. J.

## 4. DR3 errors and inconsistencies found

| Item | Finding | Handling |
|---|---|---|
| DR3:195 | Depletion stated as a flat 5 %/14 % of gross income, with no taxable-income limit and no end-use predicates | Recorded error (R18); KAT-AGG-07 governs |
| DR3:81 vs E1057 | 57M gal / 226.8 Mst = 0.2513 gal/st vs the plan's untested ≈ 0.2 gal/st derivation (≈ 26 % gap) | R1 is the test the plan already asked for ("10-K gallons") |
| DR3:12 | 1.50 Bmt × $18.50 = $27.75B, not $27.0B | Rounded tonnage; value is never recomputed from it (R3) |
| DR3:47 | 400M yd³ × 1.5 st = 600 Mst, but DR3 prints up to 630 | DR3-internal inconsistency (R8) |
| DR3:100, :227, :250 | Survey and vendor figures (93 % loyalty, +10–15 % choke-feed, 99.8 % ticket accuracy) | LowAuthorityClaim: sweep ranges only |
| 2025–2026 events | Silica stay and proposal, IIJA extension, e-ticket rules, M&A closings, 2026 diesel surge | All [U] until captured (R4–R6, R12, R17) |

## 5. Rejected or walled

- Quote-engine inputs of rival capacity or rival prices: competition wall INV-P8, REF-701. Pricing stays Sim-only
  under OPEN-PROG-1.
- Autonomous haulage, closed-loop choke-feed and other actuation: NONGOAL-1. These are simulated what-ifs only.
- Harmonization uplift from removing an overlapping rival: excluded from value and routed to counsel.
- Changes to M0 gates (BD-021.x): none. DR3 adds no M0 exit content.

## 6. Follow-ups not done in this pass

- **Plan text.** AGENTS.md wants plan changes in both the plan part and the beads. This pass edited only beads, as
  requested. The plan sections to sync are §14.4 (lease types), §20/§21 ADR-MKT-03 (schedule revisions,
  customer-delay measurand, radius negative), §22 (truck-fed yard invariant), §26 (harmonization,
  permit-duration distribution) and §32/§47 (the BD-018.02 row). These need an owner decision.
- **Appendix J E-rows** for confirmed R1–R20 rows are added after BD-018.02 dispositions them, not before.
