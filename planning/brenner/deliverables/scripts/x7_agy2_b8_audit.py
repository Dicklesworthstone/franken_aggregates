"""Independent X7 cross-examination probes for B8 (Money, accounting, tax, capital, M&A, reserves).

Runs:
1. Live KAT-16 (all 5 cases + 111/112 boundary + lost-ack capability rotation + invalid `location` dimension)
   against the existing prebuilt franken_accounting debug binary (read-only on sibling repo; writes only
   to a fresh scratch directory under /Volumes/SANDISK_SSD/tmp/franken_aggregates_brenner/agy_2/).
2. Exact-rational arithmetic & economic audits of B8's oracle (KAT-01, KAT-04, KAT-08, KAT-14,
   capital options unequal-horizon rank flips, EVSI Bayes bug, minimax-dominance collapse, and
   gym FA subprocess scale-check).
"""

from fractions import Fraction as F
import json
import os
import subprocess
import time

FA_BIN = "/Users/jemanuel/projects/franken_accounting/target/debug/fa"
SCRATCH_ROOT = "/Volumes/SANDISK_SSD/tmp/franken_aggregates_brenner/agy_2"


def dollars(v):
    cents = round(v * 100)
    sign = "-" if cents < 0 else ""
    w, r = divmod(abs(cents), 100)
    return f"{sign}{w:,}.{r:02d}"


def run_fa(cwd, book, args):
    cmd = [FA_BIN, "--book", book] + args + ["--json"]
    proc = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True)
    events = []
    for line in proc.stdout.splitlines():
        line = line.strip()
        if line.startswith("{"):
            events.append(json.loads(line))
    return proc.returncode, events, proc.stdout, proc.stderr


def last_refusal_code(events):
    for ev in reversed(events):
        data = ev.get("data") or {}
        if "refusal_id" in data:
            return data["refusal_id"]
        if "code" in data:
            return data["code"]
    return None


def live_kat16_and_fa_probes():
    print("=== 1. LIVE FA BINARY PROBES (no cargo; existing target/debug/fa) ===")
    if not os.path.exists(FA_BIN):
        print("FA binary absent:", FA_BIN)
        return
    st = os.stat(FA_BIN)
    print(f"Binary: {FA_BIN} size={st.st_size} mtime={time.strftime('%Y-%m-%d %H:%M:%S', time.localtime(st.st_mtime))}")
    ver = subprocess.run([FA_BIN, "--version"], capture_output=True, text=True)
    print("Version:", ver.stdout.strip())

    run_dir = os.path.join(SCRATCH_ROOT, f"x7_fa_live_{int(time.time())}")
    os.makedirs(run_dir, exist_ok=True)
    book = os.path.join(run_dir, "book")

    # Initialize book, chart, periods, party
    rc, ev, out, err = run_fa(run_dir, book, ["book", "create", "--name", "X7 Quarry Co"])
    assert rc == 0, (rc, out, err)
    chart_path = os.path.join(run_dir, "chart.json")
    with open(chart_path, "w") as f:
        json.dump({
            "accounts": [
                {"code": "1000", "name": "Cash", "type": "Asset", "unit": "USD"},
                {"code": "1200", "name": "Receivables", "type": "Asset", "unit": "USD"},
                {"code": "2000", "name": "Payables", "type": "Liability", "unit": "USD"},
                {"code": "4000", "name": "Sales", "type": "Revenue", "unit": "USD"},
                {"code": "6000", "name": "Expense", "type": "Expense", "unit": "USD"},
            ]
        }, f)
    rc, _, out, err = run_fa(run_dir, book, ["chart", "import", "chart.json"])
    assert rc == 0, (rc, out, err)
    rc, _, out, err = run_fa(run_dir, book, ["period", "create", "--fiscal-year", "2026"])
    assert rc == 0, (rc, out, err)
    rc, _, out, err = run_fa(run_dir, book, ["period", "open", "FY2026-P03"])
    assert rc == 0, (rc, out, err)
    party_path = os.path.join(run_dir, "V-1.json")
    with open(party_path, "w") as f:
        json.dump({"code": "V-1", "kind": "Vendor", "name": "Hauler V-1"}, f)
    rc, _, out, err = run_fa(run_dir, book, ["party", "add", "V-1.json"])
    assert rc == 0, (rc, out, err)

    def make_batch(fname, feed, batch_key, n_rows, extra_field=None):
        # Balanced: n_rows-1 debits of 1.00 USD + 1 credit of (n_rows-1).00 USD
        rows = []
        for i in range(1, n_rows):
            row = {
                "source_digest": f"{i:064x}",
                "account": "6000",
                "side": "debit",
                "amount": "1.00 USD",
            }
            if extra_field:
                row[extra_field[0]] = extra_field[1]
            rows.append(row)
        rows.append({
            "source_digest": f"{n_rows:064x}",
            "account": "2000",
            "side": "credit",
            "amount": f"{n_rows - 1}.00 USD",
        })
        with open(os.path.join(run_dir, fname), "w") as f:
            json.dump({"feed": feed, "batch_key": batch_key, "effective_date": "2026-03-15", "rows": rows}, f)

    # KAT-16 Case 1: 128 minimal dimensionless rows (feed="a", batch_key="b")
    make_batch("batch_128.json", "a", "b", 128)
    rc, ev, out, err = run_fa(run_dir, book, ["subledger", "detail", "--input", "batch_128.json", "--out", "d128.bin"])
    print(f"KAT-16 [128 min rows]: exit={rc} refusal={last_refusal_code(ev)} msg={ev[-1].get('data', {}).get('message') if ev else err}")

    # Boundary check: 112 rows (8,241 B > 8,192) vs 111 rows (8,168 B <= 8,192)
    make_batch("batch_112.json", "a", "b", 112)
    rc112, ev112, _, _ = run_fa(run_dir, book, ["subledger", "detail", "--input", "batch_112.json", "--out", "d112.bin"])
    print(f"KAT-16 [112 min rows]: exit={rc112} refusal={last_refusal_code(ev112)}")

    make_batch("batch_111.json", "a", "b", 111)
    rc111, ev111, _, err111 = run_fa(run_dir, book, ["subledger", "detail", "--input", "batch_111.json", "--out", "d111.bin"])
    d111_size = os.path.getsize(os.path.join(run_dir, "d111.bin")) if rc111 == 0 else -1
    print(f"KAT-16 [111 min rows]: exit={rc111} bytes={d111_size} (theoretical 8168)")

    # KAT-16 Case 2: 129 rows
    make_batch("batch_129.json", "a", "b", 129)
    rc129, ev129, _, _ = run_fa(run_dir, book, ["subledger", "detail", "--input", "batch_129.json", "--out", "d129.bin"])
    print(f"KAT-16 [129 rows]:     exit={rc129} refusal={last_refusal_code(ev129)} msg={ev129[-1].get('data', {}).get('message') if ev129 else ''}")

    # KAT-16 Case 3: extra `region` field in row
    make_batch("batch_reg.json", "f", "k", 2, extra_field=("region", "DFW"))
    rc_reg, ev_reg, _, _ = run_fa(run_dir, book, ["subledger", "detail", "--input", "batch_reg.json", "--out", "dreg.bin"])
    print(f"KAT-16 [extra region]: exit={rc_reg} refusal={last_refusal_code(ev_reg)} msg={ev_reg[-1].get('data', {}).get('message') if ev_reg else ''}")

    # KAT-16 Case 4 & 5: positive small batch, self-review refusal, independent review, dry-run plan, commit, verify, retry, duplicate
    make_batch("batch_ok.json", "quarry-ap", "2026-03-01", 3)
    rc_det, ev_det, _, err_det = run_fa(run_dir, book, ["subledger", "detail", "--input", "batch_ok.json", "--out", "dok.bin"])
    assert rc_det == 0, (rc_det, ev_det, err_det)
    rc_doc, ev_doc, _, err_doc = run_fa(run_dir, book, ["document", "add", "dok.bin", "--kind", "Workpaper", "--grade", "HumanUpload"])
    assert rc_doc == 0, (rc_doc, ev_doc, err_doc)
    oid = ev_doc[-1]["data"]["oid"]

    # Attempt self-review (same default uploader principal)
    rc_sr, ev_sr, _, _ = run_fa(run_dir, book, ["attest", "review", oid])
    print(f"KAT-16 [self-review]:  exit={rc_sr} refusal={last_refusal_code(ev_sr)} msg={ev_sr[-1].get('data', {}).get('message') if ev_sr else ''}")

    # Attempt feed before independent review
    rc_unrev, ev_unrev, _, _ = run_fa(run_dir, book, ["subledger", "feed", "--document", f"D:{oid}", "--date", "2026-03-15", "--key", "k-ok-1"])
    print(f"KAT-16 [unreviewed]:   exit={rc_unrev} refusal={last_refusal_code(ev_unrev)}")

    # Independent review (--as reviewer)
    rc_rev, ev_rev, _, err_rev = run_fa(run_dir, book, ["attest", "review", oid, "--as", "reviewer"])
    assert rc_rev == 0, (rc_rev, ev_rev, err_rev)

    # Dry-run plan-out on subledger feed (B8 §6.3 step 5 protocol)
    rc_dry, ev_dry, _, err_dry = run_fa(run_dir, book, [
        "subledger", "feed", "--document", f"D:{oid}", "--date", "2026-03-15",
        "--key", "k-ok-1", "--dry-run", "--plan-out", "feed.plan",
    ])
    print(f"KAT-16 [feed dry-run]: exit={rc_dry} event={ev_dry[-1].get('event') if ev_dry else err_dry}")

    # Commit plan produced by `subledger feed --dry-run --plan-out`
    rc_c1, ev_c1, out_c1, err_c1 = run_fa(run_dir, book, ["commit", "--plan", "feed.plan"])
    if rc_c1 != 0:
        print(f"KAT-16 [commit feed.plan default]: exit={rc_c1} refusal={last_refusal_code(ev_c1)} msg={ev_c1[-1].get('data', {}).get('message') if ev_c1 else err_c1}")
        # Retry with matching --grant read --grant post (since subledger feed requires read+post!)
        rc_c1g, ev_c1g, _, err_c1g = run_fa(run_dir, book, ["commit", "--plan", "feed.plan", "--grant", "read", "--grant", "post"])
        print(f"KAT-16 [commit feed.plan --grant read --grant post]: exit={rc_c1g} refusal={last_refusal_code(ev_c1g)} msg={ev_c1g[-1].get('data', {}).get('message') if rc_c1g != 0 and ev_c1g else 'OK'}")
        if rc_c1g == 0:
            entry_vid = ev_c1g[-1]["data"]["vid"]
        else:
            rc_direct, ev_direct, out_dir, err_dir = run_fa(run_dir, book, [
                "subledger", "feed", "--document", f"D:{oid}", "--date", "2026-03-15", "--key", "k-ok-1",
            ])
            entry_vid = ev_direct[-1]["data"]["vid"] if rc_direct == 0 else None
            print(f"KAT-16 [direct feed]:  exit={rc_direct} vid={entry_vid}")
    else:
        entry_vid = ev_c1[-1]["data"]["vid"]
        print(f"KAT-16 [commit plan]:  exit={rc_c1} already_recorded={ev_c1[-1]['data'].get('already_recorded')} vid={entry_vid}")

    # Verify feed
    assert entry_vid is not None
    rc_vf, ev_vf, _, _ = run_fa(run_dir, book, ["subledger", "verify-feed", entry_vid])
    print(f"KAT-16 [verify-feed]:  exit={rc_vf} reconciled={ev_vf[-1]['data'].get('reconciled') if rc_vf == 0 else None}")

    # Exact retry of direct feed
    rc_fd_ret, ev_fd_ret, _, _ = run_fa(run_dir, book, [
        "subledger", "feed", "--document", f"D:{oid}", "--date", "2026-03-15", "--key", "k-ok-1",
    ])
    print(f"KAT-16 [feed retry]:   exit={rc_fd_ret} event={ev_fd_ret[-1].get('event') if ev_fd_ret else None}")

    # Now test ordinary `fa post --dry-run --plan-out` -> `fa commit --plan` + lost-ack recovery
    ev_path = os.path.join(run_dir, "ev.txt")
    with open(ev_path, "w") as f:
        f.write("ticket register slice")
    rc_evdoc, ev_evdoc, _, _ = run_fa(run_dir, book, ["document", "add", "ev.txt", "--kind", "Workpaper", "--grade", "HumanUpload"])
    ev_oid = ev_evdoc[-1]["data"]["oid"]

    intent1 = os.path.join(run_dir, "summary1.json")
    with open(intent1, "w") as f:
        json.dump({
            "effective_date": "2026-03-15",
            "idempotency_key": "fquarry1:bk:trunk:s1:rev:2026-03:g0:p0",
            "legs": [
                {"side": "debit", "account": "1000", "amount": "100.00 USD"},
                {"side": "credit", "account": "4000", "amount": "100.00 USD"},
            ],
        }, f)
    rc_p1_dry, ev_p1_dry, _, err_p1 = run_fa(run_dir, book, [
        "post", "--intent", "summary1.json", "--evidence", f"D:{ev_oid}", "--dry-run", "--plan-out", "post1.plan"
    ])
    print(f"POST-PLAN [dry-run]:   exit={rc_p1_dry} event={ev_p1_dry[-1].get('event') if ev_p1_dry else err_p1}")
    rc_p1_c, ev_p1_c, _, err_p1c = run_fa(run_dir, book, ["commit", "--plan", "post1.plan"])
    print(f"POST-PLAN [commit]:    exit={rc_p1_c} already_recorded={ev_p1_c[-1]['data'].get('already_recorded') if rc_p1_c == 0 else last_refusal_code(ev_p1_c)}")

    # Intervening book commit (unrelated entry) BEFORE lost-ack retry of post1.plan
    intent2 = os.path.join(run_dir, "intervening.json")
    with open(intent2, "w") as f:
        json.dump({
            "effective_date": "2026-03-16",
            "idempotency_key": "intervening-1",
            "legs": [
                {"side": "debit", "account": "1000", "amount": "50.00 USD"},
                {"side": "credit", "account": "4000", "amount": "50.00 USD"},
            ],
        }, f)
    rc_int, _, _, _ = run_fa(run_dir, book, ["post", "--intent", "intervening.json", "--evidence", f"D:{ev_oid}"])
    assert rc_int == 0

    # Lost-ack exact-plan retry AFTER intervening book commit (same capability)
    rc_ret1, ev_ret1, _, _ = run_fa(run_dir, book, ["commit", "--plan", "post1.plan"])
    print(f"LOST-ACK [same cap, after intervening post]: exit={rc_ret1} already_recorded={ev_ret1[-1]['data'].get('already_recorded') if rc_ret1 == 0 else last_refusal_code(ev_ret1)}")

    # Lost-ack exact-plan retry AFTER grant/capability change (--grant read --grant post vs original post)
    rc_ret2, ev_ret2, _, _ = run_fa(run_dir, book, ["commit", "--plan", "post1.plan", "--grant", "read", "--grant", "post"])
    print(f"LOST-ACK [rotated grant read+post, same principal]: exit={rc_ret2} refusal={last_refusal_code(ev_ret2)} msg={ev_ret2[-1].get('data', {}).get('message') if ev_ret2 else ''}")

    # What if we re-dry-run summary1.json under rotated grant after lost ack?
    rc_ret3, ev_ret3, _, _ = run_fa(run_dir, book, ["post", "--intent", "summary1.json", "--evidence", f"D:{ev_oid}", "--dry-run", "--grant", "read", "--grant", "post"])
    print(f"LOST-ACK [re-dry-run with rotated grant]:           exit={rc_ret3} event={ev_ret3[-1].get('event') if ev_ret3 else ''} refusal={last_refusal_code(ev_ret3)} msg={ev_ret3[-1].get('data', {}).get('message') if ev_ret3 else ''}")

    # Duplicate source batch under new idempotency key
    rc_dup, ev_dup, _, _ = run_fa(run_dir, book, ["subledger", "feed", "--document", f"D:{oid}", "--date", "2026-03-15", "--key", "k-ok-2"])
    print(f"KAT-16 [dup batch]:    exit={rc_dup} refusal={last_refusal_code(ev_dup)}")

    # Test B8 line 250 `location` dimension vs `region` dimension in `fa dimension add`
    rc_loc, ev_loc, _, _ = run_fa(run_dir, book, ["dimension", "add", "location", "QUARRY-1", "--name", "Q1"])
    print(f"DIM [location (B8:250)]: exit={rc_loc} refusal={last_refusal_code(ev_loc)} msg={ev_loc[-1].get('data', {}).get('message') if ev_loc else ''}")
    rc_rgn, ev_rgn, _, _ = run_fa(run_dir, book, ["dimension", "add", "region", "DFW", "--name", "DFW Metro"])
    print(f"DIM [region (valid)]:    exit={rc_rgn} event={ev_rgn[-1].get('event') if ev_rgn else ''}")


def arithmetic_and_model_audits():
    print("\n=== 2. ARITHMETIC & ECONOMIC COUNTEREXAMPLES ===")

    # 2.1 KAT-04: R4's -$12,510.59 comes from exact unrounded KAT-02 #57 RSV cost, NOT a wrong number
    kat02_57_exact_unit = F(1_100_000) * F(40_000 * 20, 1_653_000) / 40_000  # 22000/1653 = 13.309134906...
    kat02_57_rounded_lot_unit = F("532365.40") / 40_000  # 13.309135
    b8_trunc_unit = F("13.309")
    print(f"KAT-04 exact RSV unit ({float(kat02_57_exact_unit):.6f}) * -940 = {dollars(-940 * kat02_57_exact_unit)}")
    print(f"KAT-04 KAT-02 lot unit ({float(kat02_57_rounded_lot_unit):.6f}) * -940 = {dollars(-940 * kat02_57_rounded_lot_unit)}")
    print(f"KAT-04 B8 truncated 13.309 * -940 = {dollars(-940 * b8_trunc_unit)} (diff $0.13)")

    # 2.2 KAT-01 California Reg. 1628 bug in b8_money_checks.py when carrier > billed freight
    prod, billed_frt, carrier_cost = 18_000, 7_000, 7_500
    gross = prod + billed_frt
    b8_formula_ca_base = gross - carrier_cost  # 17,500 (< product price!)
    legal_ca_base = prod + max(0, billed_frt - carrier_cost)  # 18,000
    print(f"KAT-01 CA freight-loss counterexample (billed $7k, carrier $7.5k): "
          f"B8 `gross-carrier` base=${b8_formula_ca_base:,} tax=${dollars(b8_formula_ca_base * F('0.0725'))} "
          f"vs legal Reg.1628 base=${legal_ca_base:,} tax=${dollars(legal_ca_base * F('0.0725'))}")

    # 2.3 KAT-08 ARO cent-rounded annual accretion drift & straight-line residual
    aro0 = F(5_000_000) / F("1.06") ** 20
    bal_cents = round(aro0 * 100)  # 155902363 cents
    for _ in range(20):
        acc = round(F(bal_cents) * F("0.06"))
        bal_cents += acc
    sl_total = 20 * round((aro0 / 20) * 100)
    print(f"KAT-08 ARO 20yr rounded annual accretion terminal = ${dollars(F(bal_cents, 100))} (drift vs $5M = ${dollars(F(bal_cents - 500_000_000, 100))})")
    print(f"KAT-08 ARO 20yr straight-line asset dep = ${dollars(F(sl_total, 100))} vs initial ${dollars(aro0)} (residual = ${dollars(F(round(aro0 * 100) - sl_total, 100))})")

    # 2.4 KAT-14 true joint interval when printed $M numerators are also rounded to ±$0.05M
    bases = [F("4985.4"), F("1964.8"), F("2568.3")]
    reported = [F("21.98"), F("8.66"), F("11.33")]
    hc = F("0.005")
    hn = F("0.05")
    lo_fixed = max([F("226.75")] + [n / (p + hc) for n, p in zip(bases, reported)])
    hi_fixed = min([F("226.85")] + [n / (p - hc) for n, p in zip(bases, reported)])
    lo_joint = max([F("226.75")] + [(n - hn) / (p + hc) for n, p in zip(bases, reported)])
    hi_joint = min([F("226.85")] + [(n + hn) / (p - hc) for n, p in zip(bases, reported)])
    print(f"KAT-14 fixed-numerator interval: [{float(lo_fixed):.6f}, {float(hi_fixed):.6f}] (width {float(hi_fixed-lo_fixed):.6f} Mt)")
    print(f"KAT-14 joint-rounded interval:   [{float(lo_joint):.6f}, {float(hi_joint):.6f}] (width {float(hi_joint-lo_joint):.6f} Mt, {float((hi_joint-lo_joint)/(hi_fixed-lo_fixed)):.2f}x wider)")

    # 2.5 Capital Options (§6.6) unequal-horizon distortion (Y5, Y6, Y7, Y8)
    r = F("0.10")
    def pv(cs):
        return sum(F(c) / (1 + r) ** t for t, c in enumerate(cs))
    def eaa(npv_val, n_years):
        # Equivalent Annual Annuity over project life n_years
        annuity_factor = (1 - (1 + r) ** (-n_years)) / r
        return npv_val / annuity_factor

    opts = {
        "Expand (Y6)":     ([-12, 0, 5, 5, 5, 5, 2], 6, 12),
        "Acquire (Y5)":    ([-20, 6, 6, 6, 6, 3], 5, 20),
        "Terminal (Y5)":   ([-8, 3, 3, 3, 3, 2], 5, 8),
        "Rail yard (Y7)":  ([-15, 0, 0, 6, 6, 6, 6, 4], 7, 15),
        "Greenfield (Y8)": (None, 8, None),
    }
    gf_succ = pv([-3, 0, 0, -21, 8, 8, 8, 8, 4])
    gf_fail = pv([-3])
    gf_ev = F("0.6") * gf_succ + F("0.4") * gf_fail
    print("CAPITAL OPTIONS unequal-life check:")
    for name, (cs, life, capex) in opts.items():
        if cs is not None:
            v = pv(cs)
            e = eaa(v, life)
            pi = v / capex
            print(f"  {name:16s} NPV=${float(v):+6.2f}M  EAA=${float(e):+6.3f}M/yr  NPV/Capex={float(pi):+.3f}")
        else:
            e = eaa(gf_ev, life)
            print(f"  {name:16s} E[NPV]=${float(gf_ev):+6.2f}M (succ={float(gf_succ):+.2f}, fail={float(gf_fail):+.2f})  EAA=${float(e):+6.3f}M/yr")

    # 2.6 EVSI non-symmetric prior bug in b8_money_checks.py:189-191
    viable, nonviable, prior, acc = 12, -8, F("0.30"), F("0.80")
    without = max(0, prior * viable + (1 - prior) * nonviable)  # max(0, -2.0) = 0
    # B8's code formula:
    b8_pos = acc * viable + (1 - acc) * nonviable
    b8_neg = (1 - acc) * viable + acc * nonviable
    b8_with = prior * (max(0, b8_pos) + max(0, b8_neg))
    b8_evsi = b8_with - without
    # Exact Bayes:
    p_pos = prior * acc + (1 - prior) * (1 - acc)
    p_neg = 1 - p_pos
    post_v_pos = (prior * acc) / p_pos
    post_v_neg = (prior * (1 - acc)) / p_neg
    ev_pos = post_v_pos * viable + (1 - post_v_pos) * nonviable
    ev_neg = post_v_neg * viable + (1 - post_v_neg) * nonviable
    exact_with = p_pos * max(0, ev_pos) + p_neg * max(0, ev_neg)
    exact_evsi = exact_with - without
    print(f"EVSI Bayes bug (prior=0.30, acc=0.80): B8 formula gives E[+|]={float(b8_pos):.2f}M EVSI={float(b8_evsi):.4f}M "
          f"vs exact Bayes E[+|]={float(ev_pos):.4f}M P(+)={float(p_pos):.2f} EVSI={float(exact_evsi):.4f}M "
          f"(error={float((b8_evsi - exact_evsi) / exact_evsi * 100):+.1f}%)")

    # 2.7 Minimax dominance (min_s Delta_s > 0) collapse on B8's own PERMIT MASK
    permit_invest = [pv([-2, 0, 6]), pv([-2, 0, 0])]
    permit_noact = [F(0), F(0)]
    min_delta_invest = min(a - b for a, b in zip(permit_invest, permit_noact))
    min_delta_noact = min(b - a for a, b in zip(permit_invest, permit_noact))
    print(f"MINIMAX DOMINANCE collapse (PERMIT MASK): min_s Delta(invest, no_act)={float(min_delta_invest):+.2f}M, "
          f"min_s Delta(no_act, invest)={float(min_delta_noact):+.2f}M -> NEITHER robust under B8 §6.8 rule!")

    # 2.8 Gym FA subprocess scale-check (⊞)
    worlds, months, posts_per_mo, sec_per_post = 4096, 2, 68, 0.118
    total_calls = worlds * months * posts_per_mo
    cpu_sec = total_calls * sec_per_post
    b2_budget_cpu_sec = 32 * 1800 * 0.75  # 43,200 CPU-s total for whole evaluation
    print(f"GYM FA SCALE-CHECK: {worlds} worlds * {months} mo * {posts_per_mo} posts = {total_calls:,} FA calls; "
          f"@ {sec_per_post}s/post = {cpu_sec:,.0f} CPU-s ({cpu_sec/3600:.2f} CPU-h) vs B2 entire budget {b2_budget_cpu_sec:,.0f} CPU-s ({cpu_sec/b2_budget_cpu_sec:.2f}x budget)")


if __name__ == "__main__":
    live_kat16_and_fa_probes()
    arithmetic_and_model_audits()
