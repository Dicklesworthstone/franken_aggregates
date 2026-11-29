# Cross-Exam X3: `agy_1` (Gemini) on `B3_gym.md` (Codex)

| Field | Record |
|---|---|
| Cross-exam | `X3` · Session `RS-20261128-how-should-frankenaggregates-b` |
| Attacker / Target | `agy_1` (Gemini) attacking `analyses/B3_gym.md` (`cod_2`, Codex) |
| Inputs checked | `analyses/B3_gym.md`, `deliverables/scripts/b3_gym_checks.py`, `intake/question_of_record.md`, `MOR_CASE.md` (incl. Verification Ledger), `planning/research/R1_mining_architecture_and_gym_pattern.md`, sibling passes `B1`, `B2`, `B4`, `B5`, `B6`, `B7`, `B8`, pinned `franken_mining@f3134cb2`, `asupersync@22b64e628`, `franken_forestry` working tree, live primary fetches 2026-11-28 |
| Audit script | `python3 -I planning/brenner/deliverables/scripts/x3_b3_audit.py` (re-ran `b3_gym_checks.py` + primary fetches + quantitative attacks) |
| Beads updated | `bb-tkx` (`H-B3-A`: **UPHOLD**), `bb-qdu` (`H-B3-B`: **AMEND**), `bb-1rs` (`H-B3-C`: **UPHOLD**), `bb-2hk` (`H-B3-D`: **AMEND**), `bb-uz2` (`H-B3-E`: **AMEND**) |
| Bottom line | Core confirmation mechanics (frozen `PolicyArtifact`, fixed denominator, telescoping `α_i`, OS-user sealer) survive attack, but seven concrete defects require amendment or kill before plan integration: (1) **4.8×–17.7× joint-power arm/CPU explosion** (`7,684–28,322` arms vs `B3:304`'s `1,600`-arm Fermi) plus 2-sided/1-sided IUT mismatch; (2) **minimax-regret vs Bayesian-EVSI contradiction** in `H-B3-E` (§3.5 EVSI drops to `$0` for accuracy `≤ 85.7%` or prior `≤ 0.24`); (3) **Cournot output-withholding antitrust loophole** (`B3:323`); (4) **omission of `RISK-17` (`E591`)** and `NoClaimFlags`; (5) **underpowered `N = 8` transfer gate** (`61.6%` at `ρ = 0.70`) and missing `RL-AGG-04` DOT letting lane; (6) **all-in `$120/h` idle-queue rate** understating dispatch days `2.8×–5.8×` vs ATRI ex-fuel/B4; and (7) **five wire-type and concurrency collisions** with B1/B4/B6/B7/B8. |

---

## 1. Locator Audit (16 Load-Bearing FACT Claims)

Every row below was re-checked at its exact cited commit, file/line, script, or URL on 2026-11-28 (`x3_b3_audit.py` + pinned `git show`).

| # | B3 Ref | Claim Audited | Verdict | Source Observation |
|---|---|---|---|---|
| 1 | `B3:47` | `franken_mining@f3134cb2`: `seal.rs:55-62,110-114`, `harness.rs:62-68,83-100`, `worlds.rs:15-34`, `dispatch.rs:1-7,19-26,39-68`, `MP:7209-7231,7268`. | **VERIFIED** | `SealKey::mint` hashes `"FMINE-SEAL-V1:" + seed_root + harness_tag`; `seed_root()` is `pub const fn`; `ScoringHarness::new` is `pub`; `ScoreCard.seed_root: u64`; 5 `MisspecKind` variants + `IdentifiabilityProbe`; `dispatch.rs` routes internal destinations only; `MP:7268` is `GATE-GEN-01`. |
| 2 | `B3:49,53,61,87` | `b3_gym_checks.py:21-56` bounded counterexamples (`100/200`, `45/20`, `-49.5/1`, `12/9 -> 16/17` flip `0.75×`, EVSI `$65`, `+$15/-$85`). | **VERIFIED** *(math)* | `python3 -I planning/brenner/deliverables/scripts/b3_gym_checks.py` reproduces every stdout figure verbatim. (Substantive defects in §3.1 and §3.5 attacked in §§2–3.) |
| 3 | `B3:55` | `franken_forestry`: `5567-5609,5665-5685,5845-5859,5861-5872,1576-1578`. | **VERIFIED** | Matches `ADR-GYM-01..10`, Rust types (`5665-5687`, 2 lines past `5685`), screening, detectors (`5861-5875`, 3 lines past `5872`), and separate OS user (`1577-1578`). |
| 4 | `B3:63` | `DR1:220` documents E187–E188; `DR2:116,319` supplies E200. | **WRONG** *(locator drift)* | `DR1:220` covers E187 only; E188 (accounting/absorption errors) is `DR1:132`. `DR2:116,319` cover buyer trade-offs and quote inputs; MOR_CASE E200 (antitrust risk in quote AI) is `DR2:282` (guardrails also `DR2:323`). |
| 5 | `B3:67` | USGS Q2 2026 MIS PDF Tables 2 & 4 give `43/50` stone + `42/50` S&G = `85/100` numeric cells; thousand metric tons; voluntary sample; 2024 MYB dollar projection. | **VERIFIED** | Parsed `mis-2026q2-conagg.pdf` (149,792 B) via `pdftotext -layout`: Table 2 = `43` numeric + `3 W` (DE, LA, NE) + `4 (5)` (AK, HI, MT, ND); Table 4 = `42` numeric + `8 (5)` (AL, AK, HI, IL, MA, ND, RI, WI) = `85/100`. P. 1 confirms voluntary limited sample and revisions; fn. 3 confirms 2024 MYB dollar basis. |
| 6 | `B3:69` | MSHA Open Data (`OGIMSHA.asp`), USGS annual methodology (MSHA worker-hour imputation), "E190/E283 were unverified in the dossier." | **VERIFIED** *(stale note)* | Primary MSHA index confirms Friday updates & coal-only production; USGS page confirms nonrespondent imputation from MSHA worker hours. Note: MOR_CASE Parts A/B list E190/E283 `EXTERNAL-UNVERIFIED`, but Verification Ledger (`MOR_CASE.md:223,240`) independently verified both. |
| 7 | `B3:71` | BLS `WPU1321` Oct 2026 = `562.372` prelim, 4-mo revision window; Vulcan Q3 2026 Ex. 99.1 = `62.7M` tons, `$22.84/t` freight-adjusted ASP, 29 d post-period. | **VERIFIED** *(via BLS flat file)* | B3's unauthenticated BLS v2 API `curl` returned `REQUEST_NOT_PROCESSED` (IP quota hit, matching `B7:537`). Official flat file `wp.data.0.Current` confirms `WPU1321 2026 M10 = 562.372 P`, `M07–M10` preliminary (`4` mo), `M06` final. Vulcan Ex. 99.1 confirms `October 29, 2026`, `62.7`, `$22.84`. |
| 8 | `B3:73–83` | Forestry `1184-1203`; `b3_gym_checks.py:70-83` table; critique that `R1:718-733` "multiplies its displayed per-quarter values by eight without a second distinct set of quarters" and diverges from formula. | **PARTIAL** *(imprecise critique)* | Forestry lines and every B3 table number (`155`, `10.81–4.88`, `65.38–12.98`, `ICC ≤ 0.014209`) reproduce (`x3_b3_audit.py` `[A1]`). **Imprecise:** R1 did not invent 8 quarters or break the formula; R1 computed per-measurand `m=5` (`2.27, 1.67, 1.19`) and `m=50` (`14.49, 8.47, 3.18`) and multiplied by `4 q × 2 measurands = 8` assuming zero cross-measurand correlation (`R1:716` flagged this as optimistic). B3's pooled-`m` fix is right; its diagnosis of R1 is inaccurate. |
| 9 | `B3:93` | Whiten 1972 (`https://www.saimm.org.za/Journal/v072n10p257.pdf`) and TxDOT CRSQC. | **PARTIAL** *(TLS error)* | TxDOT CRSQC returns HTTP 200 and matches description. Both `www.saimm.org.za` and `saimm.org.za` fail TLS hostname verification (`SSL: CERTIFICATE_VERIFY_FAILED`) `[U]`. |
| 10 | `B3:94` | VA DMM 2025 newsletter labels short tons; PA DEP 2025 XLSX rows 10 & 12 repeat `193,414`, workforce, explosives; OK 2020 PDF has `1,977,720`. | **VERIFIED** | PA XLSX row 10 (`01740601 Gettysburg Quarry`) and row 12 (`01080301 Gettysburg Quarry North`) both hold `193414` tons, `94094` explosives, `47` emp, `9761` h. OK 2020 PDF has `Dolese Bros. - LE-1170 - Coleman  1,977,720`. VA `DMMNewsletter_July2025.pdf` prints `"71.4 million short tons (Mt)"` in a page-3 raster chart (invisible to `pdftotext`, verified via `pdftoppm`). |
| 11 | `B3:95` | DOJ Dallas, TN, CA, NJ AG, and Savannah DOJ sentencing citations. | **PARTIAL** *(3/5 verified)* | Dallas (`502356/dl`), TN (`1456736/dl`), CA (`1453206/dl`) verified HTTP 200 + `pdftotext`. NJ AG returned HTTP `403`; Savannah DOJ served an Akamai PoW interstitial (not bypassed → **UNVERIFIABLE** `[U]`). |
| 12 | `B3:96` | `franken_mining@f3134cb2:docs/security/THREAT-MODEL-M0.md:62`; RFC 3161. | **VERIFIED** | Line 62 (`T9`): *"The time is whatever the host clock says... Nothing external attests them."* RFC 3161 HTTP 200. |
| 13 | `B3:162` | `asupersync@22b64e628:src/cx/cx.rs:470,3023` (`Cx` and `checkpoint()`). | **VERIFIED** *(locator)* | `cx.rs:470` is `pub struct Cx<Caps = cap::All>`; `:3023` is `pub fn checkpoint(&self)`. (Design conflict with `B1:175` attacked in §4.2.) |
| 14 | `B3:298` | `b3_gym_checks.py:59-68`: FA-1 dispatch `238/473`, `535/1,064` (`1,064` vs R1 `1,063`), `12.80/48.36` d (`≥13/49`). | **VERIFIED** *(math)* / **FLAWED BASIS** | Exact under two-sided normal planning (`α_1=0.025`, `α_10=0.05/110`). Flawed economic basis (`$120/h` vs `$71.57/$50`) and 2-sided vs 1-sided IUT mismatch; see §2.5. |
| 15 | `B3:300,357` | `b3_gym_checks.py:85-88`: joint 80% power (`106/178/226` pairs for `k=1/5/17`); `DISC` `n=200` MDE `0.218`. | **VERIFIED** | Exact (`106`, `178`, `226`, `0.21800`). Contradicts B3's `1,600`-arm Fermi and `200`-pair cap; see §2.1. |
| 16 | `B3:358` | `b3_gym_checks.py:88-89`: `0/20` → `13.91%`, `0/59` → `4.95%` one-sided 95% UB. | **VERIFIED** | Exact (`0.139108`, `0.049505`). |

**Scorecard:** 12 VERIFIED (3 with substantive caveats), 3 PARTIAL, 1 WRONG (`B3:63`). Zero fabricated citations; script math reproduces cleanly.

---

## 2. Attacks on SURVIVE Verdicts and Recommended Design Elements

### 2.1 † `H-B3-B` (`bb-qdu`) & §6.6/§6.9 (`QUAL`, `DISC`, Fermi): Joint-Power Arm/CPU Explosion and IUT Tail Mismatch

**Claim (`B3:115, 224–241, 296–304, 357–359`).** Confirm frozen hierarchies by IUT across `CorrectlySpecified` + 14 misspecification families (`01–14`) + 2 combined stresses (`07+08`, `02+09`) (`k = 17`, multiplied by terminal-mark/desk sensitivities) at 80% **joint** power, within a `1,600`-arm (`0.4–4` CPU-h) Fermi budget (`B3:304`).

**Refutation (`⊞ Scale-Check`, `x3_b3_audit.py` `[A2]`):**
1. **4.8×–38.6× arm/CPU collapse:** B3's own `B3:300` already needs `226` pairs/contrast at `i = 1, δ = 0.30, k = 17` — exceeding its own `200`-pair cap and totaling `7,684` arms (**4.8×** Fermi). At FA-1's dispatch effect (`δ = 0.20 SD`, `B3:298`), request `i = 10`, or ×2 terminal-mark/desk checks (`k = 34`), compute explodes before IPC, LP solves, or marks:

| Request `i` (`α_i`) | `δ` | `k` | Pairs/contrast (2-sided / 1-sided) | Total arms (`2·k·n`, 2-sided) | B3 30-d Dispatch (hi `200 µs/ev`) | B2 18-mo Campaign (`0.0569 s/d`) |
|---|---:|---:|---:|---:|---:|---:|
| `i=1` (`0.025`) | `0.30` | `1` | `106` / `88` (`1.205×`) | `212` | `0.5` CPU-h | `1.8` CPU-h |
| `i=1` (`0.025`) | `0.30` | `17` | `226` / `199` (`1.136×`) | **`7,684`** *(4.8×)* | `19.2` CPU-h | **`65.6` CPU-h** |
| `i=1` (`0.025`) | `0.20` | `17` | `508` / `447` (`1.136×`) | **`17,272`** *(10.8×)* | `43.2` CPU-h | **`147.4` CPU-h** |
| `i=1` (`0.025`) | `0.20` | `34` | `567` / `502` (`1.129×`) | **`38,556`** *(24.1×)* | `96.4` CPU-h | **`329.1` CPU-h** |
| `i=10` (`0.000455`) | `0.30` | `17` | `371` / `347` (`1.069×`) | **`12,614`** *(7.9×)* | `31.5` CPU-h | **`107.7` CPU-h** |
| `i=10` (`0.000455`) | `0.20` | `17` | `833` / `779` (`1.069×`) | **`28,322`** *(17.7×)* | `70.8` CPU-h | **`241.7` CPU-h** |
| `i=10` (`0.000455`) | `0.20` | `34` | `908` / `852` (`1.066×`) | **`61,744`** *(38.6×)* | `154.4` CPU-h | **`527.0` CPU-h** |

2. **Two-sided vs one-sided IUT error:** `B3:296` defines a **one-sided** IUT (superiority `> 0`; NI `> −margin`), where Berger's IUT controls Type I error at one-sided `α_i` (`z_{1−α_i}`). Using `two_sided=True` (`b3_gym_checks.py:65,85`) inflates pair counts `13%–21%` at `i = 1` (`226` vs `199` pairs for `k = 17`, needlessly breaching `200` pairs) while `B3:73` uses one-sided `α` for forecasts. (`B5:353` inverted the label, calling two-sided `238/473` "one-sided".)
3. **Long-horizon `MarkIndeterminate` collapse:** `B3:53` flips rankings at `0.75×` reserve mark and `B3:272` returns `MarkIndeterminate` when plausible continuations span the claim margin. Vulcan's audited S-K 1300 reserve prices span nearly **2×** (`$14.30–$28.10/t`, E658) and forestry found `~50%` of value in `V_cont` (`FP:5591`). On 10–20 yr `Reserve` and 30–40 yr `Franchise` seasons, plausible continuations routinely span `±25%`, rendering `H-B3-B` leaderboard promotion empty on `Franchise` (`B5 KILL-FRANCHISE-1`).

**Fix:** Partition stresses strictly by season (`k ≤ 5–7` at M1), lock one-sided `α_i` IUT tails consistently, bind explicit per-request arm/CPU ceilings to B2's measured ms/day, and retire `Franchise` (30–40 yr) from leaderboard promotion to `DecisionCard` / flip-margin underwriting.

### 2.2 † `H-B3-E` (`bb-uz2`) & §3.5 / §6.4 / §6.9 (`EVIDENCE`): Minimax-Regret vs Bayesian-EVSI Contradiction

**Claim (`B3:87–89, 106, 243–245, 361`).** `DecisionCard` uses prior-free minimax regret `max_w(max_b V(b,w) − V(a,w))` (`B3:245`) while ranking measurements via EVSI (`B3:87, 243`: `+$65` gross / `+$15` net at `$50` cost on `Hold=($4,000,$4,000)` vs `Raise=($4,200,$2,800)` with a 95%-accurate binary signal).

**Constructive refutation (`✂ Exclusion-Test`, `x3_b3_audit.py` `[A3]`):**
1. **Imperfect tests never shrink pure minimax regret:** `Regret(Hold) = $200`; `Regret(Raise) = $1,200`. If tolerance `R ≥ $200`, `Hold` already clears with zero measurement. If `R < $200`, a 95%-accurate test leaves BOTH `W1` and `W2` observationally compatible after either outcome (`5%` error), so **non-probabilistic minimax regret remains `$200/$1,200` — zero reduction!**
2. **Knife-edge hidden prior/accuracy assumptions:** Raising requires `P(W1 | signal) > 1,200 / 1,400 = 6/7 = 85.714%`.
   - At B3's invented `50:50` prior, **any diagnostic with accuracy `≤ 85.71%` gives `$0.00` gross EVSI** (`−$50` net); even at `90%` accuracy, net EVSI is `−$20`.
   - At B3's `95%` accuracy, **any prior `p ≤ 0.24` or `p ≥ 114/115 = 0.9913` gives `$0.00` gross EVSI**, and net EVSI at `$50` cost is negative for all `p < 0.44` (`−$10` at `p = 0.40`).
   - Because `W1`/`W2` are observationally equivalent with no defensible likelihood (`B3:222`), quoting `+$15` EVSI from a 50:50 prior violates B3's own epistemic rule (compare `B8:504, 515`: *"No expected-value point estimate on unweighted unknowns... EVSI stays Indeterminate"*).
3. **`GATE EVIDENCE` (`B3:361`) is cherry-pickable:** Counting cards that *"already agree across worlds"* toward the `3/10` pass bar lets `3` trivial dominant cards pass the gate even when **`0/7`** ambiguous cards are resolved by evidence.

**Fix:** Separate (i) prior-free minimax regret + flip margins from (ii) EVSI strictly gated on calibrated likelihood + prior-band positivity (`EVSI_min(p ∈ [p_lo, p_hi]) > cost + delay`, else `EvsiIndeterminate` per `B8:515`). Stratify `GATE EVIDENCE` so `≥ 3` of the *ambiguous* stratum must resolve after costed evidence.

### 2.3 † §6.7 Competition Wall (`B3:323`): Cournot Output-Withholding Loophole

`B3:323` allows **multiple live operating seats** across firms (*"Independent dispatch or production seats may coexist while all firms' commercial rules and obligations are frozen"*). In a capacity-constrained local market clearing shared demand, co-adapting **production/campaign/dispatch** agents across competing firms can learn **tacit output restriction / capacity withholding (Cournot collusion)** without touching prices — equally *per se* unlawful under Sherman Act §1 (`B4:423, 459`). [`B4:448`](file:///Users/jemanuel/projects/franken_aggregates/planning/brenner/analyses/B4_markets_pricing_logistics.md#L448-L452) already closes this (*"all collaborating desks belong to one operator. Outside supply and buy-side actions come from sealed independent exogenous policies"*). **KILL** cross-firm live operating seats in `B3:323`.

### 2.4 † §6.1 / §6.7 / §6.9: Omission of `RISK-17` (`E591` Rider) and `NoClaimFlags`

1. **`E591` omitted:** Grep of `B3_gym.md` finds **zero** occurrences of `E591`, `RISK-17`, `OpenAI`, `Anthropic`, or `rider`, despite B3 consuming `asupersync::Cx` (`B3:162`) and specifying LLM-authored policies / `BL-A8` (`B3:161, 259`). `asupersync@22b64e628:LICENSE:18-39` (E591 VERIFIED) expressly bars Restricted-Party use in an *"evaluation harness ... for machine learning"* absent written waiver. Unlike B1 (`GATE-LIC-01`), B5 (`FQUARRY-REF-269`), and B7 (`B7:437, 520`), B3 defines no pre-M0 licence gate.
2. **`NoClaimFlags` omitted:** Neither `Receipt` (`B3:151`) nor `DecisionCard` (`B3:153`) embeds the constant-false `NoClaimFlags` ZST (`R1:746–756` lists 6 flags; `B1:417` and `B7:477` list 5 with diverging names).

**Fix:** Wire `GATE-LIC-01` / `FQUARRY-REF-269` pre-M0 (fail-closed: non-restricted models only until written waiver) and embed the reconciled 7-flag `NoClaimFlags` ZST (`execution_authorized`, `regulatory_compliance_claim`, `reserve_disclosure_claim`, `geotechnical_signoff`, `source_qualification_claim`, `customer_offer_claim`, `competition_law_clearance_claim`) on `ConfirmationReceipt` and `DecisionCard`.

### 2.5 ⊞ §6.6 Dispatch Cost Basis (`B3:298, 302`): `$120/h` Idle-Wait Distortion

Pricing 2 min of scale-house wait at `$120/h` (`$0.16/st`) treats idle queue time as full highway driving cost. ATRI 2024 ex-fuel hourly cost is **`$71.57/h`** (MOR_CASE E679 VERIFIED) and `B4:473, 491` separates `$1.10/mi` distance cost from **`$50/h`** time cost. Holding cash noise `SD = $0.80/st` fixed (`x3_b3_audit.py` `[A4]`):
- `$120/h` (B3/R1): `δ = $0.1600/st` → `238` loads → **`12.8 / 48.4` days** (`ICC = 0.05 / 0.20`).
- `$71.57/h` (ATRI E679): `δ = $0.0954/st` → `669` loads → **`36.0 / 135.9` days** (`2.81×`).
- `$50/h` (B4 time-only): `δ = $0.0667/st` → `1,369` loads → **`73.7 / 278.2` days** (`5.76×`).

**Fix:** Require **physical elapsed minutes per offered load** as the mandatory primary statistical estimand for dispatch pilots (`δ/SD = 2/10 = 0.20` invariant to `$/h`), mapping USD strictly through contracted detention / displaced-hire incidence (`B4:417–419`).

### 2.6 ⊞ §6.8 Transfer Cohort (`N = 8`), BLS API Fragility, and §6.9 `PX` (`0/20` vs `0/59`)

1. **`N = 8` transfer gate underpowered (`B3:347`):** Under i.i.d. Fisher-$z$ (`x3_b3_audit.py` `[A5]`, matching `B5:344–351`), `N = 8` requires `r_min = 0.626 > 0.50` for 90% CI `> 0`, yielding **`33.8%` power at `ρ = 0.50`** and **`61.6%` at `ρ = 0.70`** (worse under block bootstrap). Raise to **`N = 12`** (`r_min = 0.499`, **`83.0%` power at `ρ = 0.70`**, `5.0%` false pass at `ρ = 0`).
2. **BLS API quota fragility (`B3:71, 338`):** Unauthenticated BLS v2 API returned `REQUEST_NOT_PROCESSED` on 2026-11-28. Pin BLS bulk flat file `wp.data.0.Current` as primary resolver transport.
3. **`PX` `0/20` leak risk (`B3:358`):** `0/20` leaves a `13.91%` 95% UB and gives a `5%`-leaky exploit a **`35.85%`** chance of passing (`[A6]`). Require **`0/59`** (`4.95%` UB; `4.85%` pass at `5%` leak) for M1+ confirmation admission; keep `0/20` for M0 smoke only.

### 2.7 Failed Attack (Reported Plainly)

**Attempted attack on `α_i = 0.05/[i(i+1)]` and fixed-denominator fault rules (`B3:53, 193, 294–296`).** Tested whether withdrawal, revision renaming, or candidate crashes on adverse seeds could reset α-spend or bias paired averages. **Attack FAILED:** B3 locks equivalent task revisions onto one spend ledger, commits before draws, blocks ledger resets on withdrawal/replay/sealer failure, and distinguishes symmetric `StudyFault` (`Inconclusive`) from `CandidateFault` (`Ineligible`, retained in fixed denominator). Both mechanisms hold.

---

## 3. Audit of KILL and DOWNGRADE Verdicts

| Bead / ID | B3 Verdict | Refuter Audit | Resurrection? | Disposition |
|---|---|---|---|---|
| `bb-tkx` **H-B3-A** | **KILL** | Mining `seal.rs` refuter is **VERIFIED**; `B3:49` `sum([100,100]) = 200` is a **strawman** (elementary VecEnvs sum per-step increments `[100,0] = 100`). | **No.** Dead as confirmation interface due to `10^5`-step interactive LLM cost (`FP:5569`) and online truth probing; step adapter already salvaged for discovery. | **UPHOLD** *(amend rationale to drop strawman)* |
| `bb-1rs` **H-B3-C** | **DOWNGRADE** | Two-truck queue fixture (`45` vs `20` min, zero evidence bought) cleanly refutes sole-unit sufficiency. | **No.** Retain paid evidence as costed action under §2.2 EVSI gate. | **UPHOLD** |
| `bb-2hk` **H-B3-D** | **DOWNGRADE** | Exact `n_eff` arithmetic (`2.4–32 yr` fixed-n) and non-identifiability decisively kill a 1-yr management scoreboard. | **No** for management ranking; **amend** lane roster for `RL-AGG-04` (§4.3). | **AMEND** |

---

## 4. Cross-Pass Integration Audit

### 4.1 Crate Map & Sealer (`B3` vs `B1` / `B5` / `B7`)
`B3:124`'s *"sealer executable with a private dependency closure"* conflicts with `B1:411` omitting `fquarry-sealer` from its 12-crate list (risking shared visibility inside `fquarry-gym`), while `B5:448` creates `fquarry-sealer` at M0 but drops `B1`'s std+serde `fquarry-wire` cross-closure airlock. **Reconcile at ≤ 12 main crates through M1:** M0 (8): `fquarry-{wire,core,contract,ledger,runtime,sealer,verify,cli}` + M1 (+4 = 12): `fquarry-{recon,plant,market,gym}` (folding `world` into `gym`/`sealer` and M1 `materials` into `plant::materials` until M2; `ingest/` isolated). Explicitly resolve `R1 R-9` (macOS developer sealer runs `UnsealedDiscovery`; sealed confirmation requires Linux CI or a `launchd` `_fquarry_sealer` account).

### 4.2 Toolchain & `asupersync::Cx` (`B3` vs `B1`)
`B3:162` puts `asupersync::Cx` on the gym execution path, contradicting `B1:175` (which confines `Cx` to `fquarry-runtime`/`fquarryd` and passes virtual `AggTime`, Philox `StreamKey`, and `&mut dyn FnMut() -> bool` into pure domain/gym steppers). (`main/` is on `nightly-2026-08-31` because `asupersync@22b64e628:rust-toolchain.toml:7` pins it and M1 `fsci-spatial` uses `#![feature(portable_simd)]`, E577.) **Amend `B3:162`** to keep pure gym steppers `asupersync`-free.

### 4.3 Real-World Forecast Lane (`B3` vs `B5` vs `MOR_CASE Part H`)
`B3:335–343` leads with USGS MIS (`5.0–25.0 yr` AV) and BLS `WPU1321` (`27.1 yr` AV) and omits state DOT lettings (`RL-AGG-04`). `B5:22, 95` shows only `RL-AGG-04` (`WSDOT UBA` + `ODOT-OR` + `TxDOT`, `300–600` awards/yr → `1.96–2.50 yr` AV at `ρ = 0.05`) powers within 24 months, while `MOR_CASE E191` (`DR1:261`) and `B5 §4` confirm DOT unit prices are **installed contractor prices**, not quarry FOB. **Reconciliation:** Adopt `RL-AGG-04` as the sole 24-month powered lane, prioritizing **awarded aggregate quantities** (clean physical public-works demand) alongside installed-bid unit prices strictly typed `MeasurandFamily::Contract` under `NL-AGG-1` (barred from FOB calibration); retain USGS MIS (`shares_input_with: ["msha.hours"]`), BLS `WPU1321` (flat file), MSHA hours, issuers, and VA/PA/OK annual as descriptive calibration monitors.

### 4.4 Power Arithmetic Reconciliation (`R1` vs `B3` vs `B5`)

| Quantity | R1 | B3 | B5 | Adjudicated Truth (`x3_b3_audit.py`) |
|---|---|---|---|---|
| FA-1 dispatch (`δ=$0.16, SD=$0.80, i=1/10`) | `238/473` (`535/1,063`); `12.8/48.4 d` | `238/473` (`535/1,064`); `13/49 d` | `238/473` (`535/1,064`); `12.8/48.4 d` *(mislabeled 1-sided)* | 2-sided = `238/473` (`13/49 d`); **1-sided IUT** = `197/433` (`11/41 d`). Lock **physical minutes** primary to avoid `$120` vs `$71.57/$50` `2.8×–5.8×` error. |
| USGS MIS `n_eff/yr` (`ρ=0.05/0.10/0.30`) | `115.9 / 67.8 / 25.5` *(100 cells, 0 cross-corr)* | `65.38 / 36.17 / 12.98` *(85 cells)* | `65.4 / 36.2 / 13.0` *(85 cells)* | **B3 & B5 agree (`85` uncensored cells).** R1 overcounted `1.77×–1.96×`. |
| Issuer `n_eff/yr` (`ρ=0.30/0.50/0.80`) | `18.2 / 13.3 / 9.5` | `10.81 / 7.27 / 4.88` *(5×2)* | `10.3 / 7.1` *(4×2 post-Arcosa)* | Both fix R1's zero-correlation bug; 4 vs 5 issuers (`14–32` vs `15–33` yr fixed-n) stays `OPEN` until issuer perimeter locks. |
| Anytime-valid factor (`δ=0.20`) | `~325` (`~2.1×`) | `325` (`2.10×`) | `341` (`2.20×`) | `< 5%` gap (`FP:1191` cites `2.1–2.3×`); calibrate exact e-process in M0. |
| FA-5 validity cohort `N` | `8` | `8` (`B3:347`) | **`12`** (`B5:350`) | **Adopt `N = 12`** (`83.0%` vs `61.6%` power at `ρ = 0.70`). |

### 4.5 Fidelity, Authority, Identity & Money Seams (`B3` vs `B2`/`B4`/`B6`/`B7`/`B8`)
- **Fidelity (`B3` vs `B2`/`B1`/`B5`):** Bind B2's `T0`/`T1`/`T2` tier and promotion budget (`B2:433`) into `TaskSpec` so policies cannot blow compute budgets; align M1 Campaign to B5's 4-SKU `T0` `Analog-Limestone-01` (`k ≤ 5` stresses, `≤ 1,000` pairs total) before M2 `WhitenCrusherSolver` (`B1`/`B2`).
- **Authority & wire types (`B3` vs `B7`/`B4`/`B6`/`B8`):** Unify five colliding schemas in `fquarry-wire`:
  1. Replace `B3::Action(observed_revision)` with `B7::ActionIntent(OccurrenceId, BasisRef)` + adapter-derived `EffectDelta` (scalar revision causes false staleness and lets agents self-declare debits, `B7:97–105, 262–272`).
  2. Replace `B3:183`'s deferred cross-desk propagation with `B7:288–292`'s **atomic single-cell batch arbitration** at the clock boundary (preventing concurrent double-booking of shared stock/slots/ponds while keeping B3's frozen simultaneous observation cuts).
  3. Rename `B3::Receipt` → **`ConfirmationReceipt`** distinct from `B7::DecisionReceipt`.
  4. Unify four diverging `DecisionCard` structs (`B3:153`, `B4:560`, `B6:473`, `B8:498`) into one wire schema carrying witnesses, minimax regret, B8's one-way/joint flip margins, gated EVSI (`EvsiIndeterminate` default), fallback, and `NoClaimFlags`.
  5. Merge `B3`/`B7` `ForecastRecord` (adding B7's `privacy_class`, supersession chain, expected panel manifest, offline verifier outcomes) and carry optional `plan_of_record_digest` on `TaskSpec`/`PolicyArtifact`.
- **Identity (`B3` vs `B4`/`B6`):** Bind `WorldSpec` (`B3:220`) to `B6::WorldSeedSpec`, `B4`'s six typed identities (`source, site, lot, gate, legal_entity, customer_project`), and MSHA portable-plant relocation episodes (`24.4%` Stone, `49.1%` S&G, E721).
- **Money (`B3` vs `B2`/`B4`/`B8`):** Consume B2 conserved parcels, B4's freight-billing vs carrier-cost split, and B8's `EconomicEvent`/`CostLot` rules covering §613 5%/14% depletion (`$325k/yr` cash swing, `B8:104`) and unrealized intercompany stockpile elimination (`$7k` on `10k st`, `B8:97`).

---

## 5. Disposition Table

| ID | Target Verdict | Disposition | Decisive Evidence | What the Plan Should Do |
|---|---|---|---|---|
| **H-B3-A** (`bb-tkx`) | KILL | **UPHOLD** *(amend rationale)* | `seal.rs:55-62,112` exposes `seed_root()` (VERIFIED); `sum([100,100])` (`B3:49`) is a strawman, but interactive stepping fails `10^5`-step latency & truth probing. | Keep KILL for confirmation; cite seed leak + multi-clock interactivity/probing (drop strawman); keep discovery step adapter. |
| **H-B3-B** (`bb-qdu`) | SURVIVE (amended) | **AMEND** | `k=17` joint 80% IUT needs `7,684–28,322` arms (`19–242+` CPU-h) vs `1,600`-arm Fermi (`[A2]`); 2-sided/1-sided tail mismatch; `Franchise` marks (`E658` 2× spread) force `MarkIndeterminate`. | Limit M1 active stresses to `k ≤ 5–7`, lock one-sided `α_i` IUT, cap request arms/CPU via B2 ms/day, and move `Franchise` to `DecisionCard` (`KILL-FRANCHISE-1`). |
| **H-B3-C** (`bb-1rs`) | DOWNGRADE | **UPHOLD** | Two-truck queue fixture (`45` vs `20` min, 0 evidence bought) cleanly refutes sole-unit sufficiency. | Keep paid observations as costed actions subject to `H-B3-E`'s gated EVSI rule. |
| **H-B3-D** (`bb-2hk`) | DOWNGRADE | **AMEND** | Macro lanes take `2.4–32 yr` fixed-n and don't identify site actions (VERIFIED), but B3 omitted `RL-AGG-04` DOT lettings (`1.96–2.50 yr` AV) and used underpowered `N = 8`. | Keep DOWNGRADE; add `RL-AGG-04` (`AwardedQuantity` + `InstalledBidPrice` under `NL-AGG-1`), raise `N = 12`, ingest BLS via `wp.data.0.Current`. |
| **H-B3-E** (`bb-uz2`) | SURVIVE (amended) | **AMEND** | On §3.5 fixture, imperfect tests give 0 minimax-regret reduction and EVSI = `$0` for accuracy `≤ 85.7%` or prior `≤ 0.24` (`[A3]`); `GATE EVIDENCE` lets dominant cards pass `3/10`. | Split prior-free minimax regret/flip margins from prior-interval-gated EVSI (`EvsiIndeterminate` default); stratify `GATE EVIDENCE` (`≥ 3` ambiguous resolved). |
| **§6.1** Interfaces, `Cx`, Sealer | DESIGN | **AMEND** | `B3:162` conflicts with `B1:175` (`Cx` boundary); 5 schema collisions with B4/B6/B7/B8; drops `NoClaimFlags`; `R1 R-9` macOS sealer custody open. | Dedicated M0 `fquarry-sealer` crate + `fquarry-wire`; confine `Cx` to `runtime`/`sealer`; unify wire structs & 7-flag `NoClaimFlags`; state macOS/Linux sealer rule. |
| **§6.2** Time & Whole Company | DESIGN | **AMEND** | `B3:183` deferred cross-desk propagation risks simultaneous double-booking vs `B7:288–292` atomic cell. | Keep B3 frozen observation cuts; commit same-clock multi-desk deltas atomically via B7's single company admission cell. |
| **§6.3–§6.4** Flagships & Worlds | DESIGN | **AMEND** | `WorldSpec` omits B4's 6 identities, B6's `WorldSeedSpec`, and portable-plant relocations (`E721`). | Bind `WorldSpec` to `B6::WorldSeedSpec` + B4 identities + portable episodes; tie M1 to B5 `Analog-Limestone-01`. |
| **§6.5** Baselines & Terminal | DESIGN | **AMEND** | Omits B8 §613 depletion cash (`$325k/yr`), affiliate stockpile elimination (`$7k/10k st`), and B4 freight-vs-carrier split. | Consume B2 parcels, B4 freight/detention incidence, and B8 `EconomicEvent`/`CostLot` eliminations and tax schedules. |
| **§6.6** Scoring & Dispatch | DESIGN | **AMEND** | `$120/h` idle rate understates dispatch days `2.8×–5.8×` vs ATRI E679 (`$71.57/h`)/B4 (`$50/h`); α-spend & fixed denominator survived attack (§2.7). | Lock physical minutes/offered load as primary dispatch estimand; standardize one-sided `α_i`; retain telescoping `α_i` & fixed denominator. |
| **§6.7** Isolation & Market Wall | DESIGN | **KILL** *(rival seats)* / **AMEND** *(E591)* | `B3:323` permits competing-firm live production/dispatch seats (Cournot withholding loophole vs `B4:448`); omits `E591` rider. | **Kill** cross-firm live operating seats (`B3:323`, one operator per run only); add pre-M0 `GATE-LIC-01` / `FQUARRY-REF-269`. |
| **§6.8** Real Forecast Lane | DESIGN | **AMEND** | Missing `RL-AGG-04`; `N = 8` underpowered (`61.6%` at `ρ = 0.70`); BLS v2 API rate-limited. | Add `RL-AGG-04` (`Contract` lane); keep USGS/BLS/MSHA/Issuer/State-annual as calibration monitors; raise `N = 12`; use BLS flat files. |
| **§6.9** Gates & Milestones | DESIGN | **AMEND** | `PX` `0/20` misses `5%`-leaky exploit `35.85%`; `EVIDENCE` unstratified; missing `GATE-LIC-01`, `KILL-FRANCHISE-1`, and `QUAL` CPU cap. | Raise M1+ `PX` to `0/59` (`4.95%` UB); stratify `EVIDENCE`; add `GATE-LIC-01` & `KILL-FRANCHISE-1`; cap `QUAL` arms/CPU. |

---

## 6. Decisive Premises the Adjudicator Must Check (8 Cheap Checks)

1. **Joint-power arm/CPU cap & IUT tail:** Run `python3 -I planning/brenner/deliverables/scripts/x3_b3_audit.py` (`[A2]`): confirm `k = 17` takes `7,684–28,322` arms (`65–242` CPU-h on B2's 18-mo hybrid campaign vs B3's `1,600`-arm Fermi), then set the M1 active-stress cap (`k ≤ 5–7`) and uniform **one-sided** `α_i` IUT tails.
2. **H-B3-E minimax-regret / EVSI split:** Inspect `[A3]` in `x3_b3_audit.py`: verify §3.5 EVSI is `$0` for accuracy `≤ 85.71%` or prior `p ≤ 0.24` and imperfect tests give 0 minimax-regret reduction; enforce `EvsiIndeterminate` (`B8:515`) when uncalibrated and stratify `GATE EVIDENCE` (`≥ 3` ambiguous cards resolved).
3. **Antitrust wall (`B3:323` vs `B4:448`):** Compare `B3:323` against `B4:448`: ratify single-operator-per-run (killing cross-firm live production/dispatch seats to close Cournot output-withholding risk).
4. **`RISK-17` (`E591`) rider blocker:** Run `git -C /Users/jemanuel/projects/asupersync show 22b64e628:LICENSE | sed -n '18,39p'`: confirm `"evaluation harness"` coverage and mandate `GATE-LIC-01` / `FQUARRY-REF-269` pre-M0 before evaluating Restricted-Party agents (`BL-A8`).
5. **Forecast lane & `N = 12` validity cohort:** Inspect `[A5]` in `x3_b3_audit.py` and `B5:89–99`: confirm `N = 8` gives only `61.6%` power at `ρ = 0.70` vs `83.0%` at `N = 12`, and ratify `RL-AGG-04` (`AwardedQuantity` + `InstalledBidPrice` under `NL-AGG-1`) as the sole 24-month powered prospective lane.
6. **Dispatch estimand (`$120/h` vs `$71.57/$50`):** Inspect `[A4]` in `x3_b3_audit.py`: verify idle-rate bias inflates days from `13/49` to `36/136` or `74/279` at fixed cash SD, and lock **physical minutes/offered load** as primary dispatch estimand.
7. **Wire-type, `Cx`, and cell unification (`B3` vs `B1`/`B7`):** Compare `B3:141–162, 183` with `B1:175` and `B7:262–292, 381–406`: lock `fquarry-sealer` as its own M0 crate + `fquarry-wire`, keep `Cx` out of pure gym steppers, adopt B7's atomic single-cell commit with `ActionIntent`/`BasisRef`/`EffectDelta`, and unify `ConfirmationReceipt`, `DecisionReceipt`, `DecisionCard`, and 7-flag `NoClaimFlags`.
8. **`PX` gate (`0/20` vs `0/59`) & macOS sealer custody (`R1 R-9`):** Inspect `[A6]` in `x3_b3_audit.py` (`35.85%` vs `4.85%` miss probability at `5%` leak) and ratify `0/59` for M1+ confirmation plus the Linux CI / `launchd` sealer custody rule.
