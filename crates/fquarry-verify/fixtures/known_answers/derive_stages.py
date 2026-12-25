#!/usr/bin/env python3
"""Derive the registered stage of a known-answer battery from its fixtures, without any product code.

A gate's `stage.json` is what the verifier registers before a run: the steps in order, their exits, and the digest of
each step's canonical output. Every value here comes from the fixture files, whose expected answers were derived by hand
or by a pinned oracle (see each gate's README), so a wrong product answer cannot register itself as the expected one.

    python3 -I derive_stages.py write gate-cap-01    create stage.json (it must not exist yet)
    python3 -I derive_stages.py check gate-cap-01    exit 8 unless stage.json is exactly what the fixtures give
    python3 -I derive_stages.py steps gate-cap-01    one line per step: name, exit, refusal or -, output digest, the
                                                     digest of all input files together, and the world
    python3 -I derive_stages.py inputs gate-cap-01   each input file, as NAME=PATH
    python3 -I derive_stages.py oracle gate-cap-01   run the gate's oracles and print what they say; exit 8 unless each
                                                     says what the fixtures expect, and each recorded program is still
                                                     the recorded one with the recorded output
"""

import hashlib
import json
import math
import re
import struct
import subprocess
import sys
import tempfile
import tomllib
import zlib
from collections import Counter
from datetime import date
from decimal import Decimal, getcontext
from fractions import Fraction
from functools import partial
from itertools import combinations, count, permutations, product
from pathlib import Path
from statistics import NormalDist
from types import SimpleNamespace

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[3]
sys.dont_write_bytecode = True
sys.path.append(str(REPO / "tests/e2e/lib"))
from b3sum import blake3_hex as blake3, derive_key_hex  # noqa: E402
getcontext().prec = 60
if not __debug__:
    print("python3 -O would leave out every check that this file makes with `assert`", file=sys.stderr)
    sys.exit(5)


def jcs(value) -> bytes:
    """RFC 8785 bytes. Every value here is a string, a bool, null or a small integer, and every key is ASCII."""
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode()


class Step:
    """A step with the output it must produce. A control also has a refusal code. The world is `Sim` for records that this
    project made up and `Reality` for a captured public document, where a gate says which of its steps read which."""

    def __init__(self, name, output, exit_code=0, refusal=None, world="Replay"):
        self.name, self.output, self.exit_code, self.refusal, self.world = name, output, exit_code, refusal, world


class Oracle:
    """What a recorded oracle must say for the fixtures to hold. `section` names the one function of it to run."""

    def __init__(self, record, says, section=None):
        self.record, self.says, self.section = record, says, section


class Derivation:
    """An oracle for a gate without a recorded one: rows of a label, the value worked out here from the fixtures' inputs
    in exact fractions, and the value that the fixtures expect."""

    def __init__(self, rows):
        self.rows = rows


def refusal_exits():
    registry = tomllib.loads((REPO / "registries/refusals.toml").read_text())["refusals"]
    return {row["code"]: row["exit"] for row in registry}


def refused(name, cut, refusal, exit_code, **observed):
    """The step of a control that must be refused."""
    return Step(name, {
        "actual_exit": exit_code,
        "actual_refusal": refusal,
        "control_id": name,
        "cut": cut,
        "expected_exit": exit_code,
        "expected_refusal": refusal,
        "synthetic": True,
        **observed,
    }, exit_code, refusal)


def cap_01(load, _digest):
    cut = "m0-gate-cap-01-cut-001"
    names = ["e020-dcf", "e020-land", "e020-day-zero-mutation", "b8-terminal-vs-rail-diagnostic"]
    fixtures = {name: load(name) for name in names}
    steps = []
    for name in names[:3]:
        fixture, expected = fixtures[name], fixtures[name]["expected"]
        steps.append(Step(name, {
            "case_id": fixture["case_id"],
            "cut": cut,
            "is_mutation_diagnostic": fixture["is_mutation_diagnostic"],
            "land_plus_mutation_exact_ratio": expected.get("land_plus_mutation_exact_ratio"),
            "land_pv_exact_ratio": expected.get("land_pv_exact_ratio"),
            "npv_cents": expected["npv_cents"],
            "npv_display_m": expected["npv_display_m"],
            "npv_exact_ratio": expected["npv_exact_ratio"],
            "step_id": name,
            "synthetic": fixture["synthetic"],
        }))
    for spec in fixtures["e020-dcf"]["negative_controls"]:
        steps.append(refused(
            spec["control_id"], cut, spec["expected_refusal"], spec["expected_exit"],
            observed_npv_display_m=spec["expected_npv_display_m"],
            observed_npv_exact_ratio=spec["expected_npv_exact_ratio"],
        ))
    ranking = fixtures["b8-terminal-vs-rail-diagnostic"]["expected"]
    steps.append(refused(
        "ranking-diagnostic", cut, ranking["ranking_refusal_code"], ranking["ranking_refusal_exit"],
        terminal_eaa_lead_exact_ratio=ranking["terminal_eaa_lead_exact_ratio"],
        terminal_eaa_lead_pct_1dp=ranking["terminal_eaa_lead_pct_1dp"],
    ))
    dcf = "DCF (USD M) " + " | ".join(fixtures[name]["expected"]["npv_display_m"] for name in names[:3])
    return {
        "gate": "GATE-CAP-01",
        "scope": "bd-021.02-gate-cap-01-m0",
        "roster_id": "gate-cap-01-m0-v1",
        "cut": cut,
        "entrypoint": "builtin_gate_cap01_v1",
        "oracle": "b8-money-checks-python3-I",
        "oracles": [Oracle("b8-money-checks-py-dcf", [dcf])],
        "fixtures": names,
        "steps": steps,
    }


# The fields of its `[expected]` table that each accounting case reports.
ACCT_01_REPORTS = {
    "kat-agg-01": """principal_revenue_cents principal_carrier_cost_5020_cents agent_net_revenue_cents tx_tax_cents
        ca_base_cents ca_tax_cents ca_floor_base_cents ca_floor_tax_cents reg1628_c7_measure_cents
        reg1628_c5_shipment_measure_cents reg1628_c5_destination_measure_cents tx_tie_cents""",
    "kat-agg-02": """rsv_cents rsv_unit_cost_57 physical_cents screenings_nrv_cents
        physical_screenings_writedown_cents byproduct_main_cents""",
    "kat-agg-03": """exact_rate_usd_per_st low_absorbed_cents low_abnormal_idle_5050_cents in_band_absorbed_cents
        above_normal_absorbed_cents""",
    "kat-agg-04": """book_close_st survey_st variance_st exact_adjustment_cents lot_cost_adjustment_cents
        literal_adjustment_cents early_rounding_gap_cents auto_plug_cents supported_correction_cents""",
    "kat-agg-05": "production_rate_usd_per_st development_rate_usd_per_st",
    "kat-agg-06": """h1_rate_usd_per_st h1_depletion_cents h2_rate_usd_per_st h2_depletion_cents
        full_year_depletion_cents units_produced_inventory_depletion_cents""",
    "kat-agg-07": """gross_income_from_property_cents cost_depletion_cents base_allowed_cents
        non_agg_14pct_allowed_cents weak_year_allowed_cents zero_cap_allowed_cents cfr_example_cents""",
    "kat-agg-08": """initial_pv_cents year1_accretion_cents straight_line_annual_charge_cents year5_carrying_cents
        year20_liability_before_payment_cents cumulative_total_asset_charges_cents year20_net_asset_cents
        revision_layer_pv_cents revision_layer_year1_accretion_cents""",
    "kat-agg-09": "year1_advance_1710_cents year2_expense_cents year2_cash_cents expired_recoup_cents",
    "kat-agg-10": "q1_rebate_liability_cents q1_revenue_cents q3_cumulative_reversal_cents",
    "kat-agg-11": """base_elim_4015_cents base_elim_unrealized_1360_cents consolidated_consumed_cost_cents
        consolidated_bin_inventory_cents external_cash_cents""",
    "kat-agg-12": "excess_tons_st allowance_cents",
    "kat-agg-13": """gross_dtl_cents aro_dta_cents net_dtl_cents net_identifiable_assets_cents goodwill_cents
        parity_goodwill_cents""",
    "kat-agg-14": """joint_lower joint_upper accept_226_784_valid reject_226_800_valid diagnostic_fixed_lower
        diagnostic_fixed_upper""",
    "kat-agg-15": """ordinary_extraction_tax_cents ordinary_first_removal_or_sale_tax_cents
        stockpile_private_storage_tax_cents stockpile_first_use_tax_cents footprint_contiguous_move_tax_cents
        footprint_beyond_removal_or_sale_tax_cents replay_additional_tax_cents documented_non_imposition_tax_cents
        mn_st_tax_cents mn_yd3_tax_cents oh_st_tax_cents""",
    "kat-agg-18": """posterior_mean_st posterior_variance_st2 posterior_sd_rounded_2dp z_score_rounded_3dp
        req_a_auto_spill_theft_plug_cents req_b_revision_disposition req_c_significant_unidentified_disposition
        req_d_repeated_same_sign_disposition""",
}


def ratio(value) -> Fraction:
    return Fraction(int(value["num"]), int(value["den"]))


def usd(value, places=2):
    """An amount as the oracles print it. A fixture gives a string of cents or an exact ratio of dollars."""
    exact = ratio(value) if isinstance(value, dict) else Fraction(value) / 100
    return f"{float(exact):,.{places}f}"


def acct_01(load, digest):
    cut = "m0-gate-acct-01-cut-001"
    names = list(ACCT_01_REPORTS)
    fixtures = {name: load(name) for name in names}
    expected = {name: fixtures[name]["expected"] for name in names}
    outputs = {
        name: {field: expected[name][field] for field in fields.split()} for name, fields in ACCT_01_REPORTS.items()
    }
    outputs["kat-agg-01"]["freight_adjusted_asp"] = expected["kat-agg-01"]["freight_adjusted_asp_usd_per_st"]
    outputs["kat-agg-12"]["policy_is_issuer_oracle"] = fixtures["kat-agg-12"]["inputs"]["policy_is_issuer_oracle"]
    # Requirement (e) of KAT-AGG-18: the book holds the revised tons at the unit cost, rounded once, half-even.
    tons = ratio(expected["kat-agg-18"]["posterior_mean_st"])
    unit_cost = ratio(fixtures["kat-agg-18"]["inputs"]["unit_cost_usd_per_st"])
    outputs["kat-agg-18"]["req_e_book_digest"] = blake3(jcs({
        "schema": "fquarry.kat18.book.v1",
        "book_st": str(tons),
        "book_cents": str(round(tons * unit_cost * 100)),
    }))
    steps = [
        Step(name, {
            "case_id": fixtures[name]["case_id"],
            "cut": cut,
            "fixture_digest": digest(name),
            "outputs": outputs[name],
            "step_id": name,
            "synthetic": fixtures[name]["synthetic"],
        })
        for name in names
    ]
    specs = {spec["control_id"]: spec for name in names for spec in fixtures[name].get("negative_controls", [])}
    steps += [refused(name, cut, spec["expected_refusal"], spec["expected_exit"]) for name, spec in specs.items()]
    # BD-021.01: a missing money basis and a zero denominator are both refused before any arithmetic.
    steps += [refused(name, cut, "FQUARRY-REF-104", 3) for name in ("missing-basis", "zero-denominator")]

    def row(label, name, *fields):
        amounts = []
        for field in fields:
            value = expected[name][field]
            amounts += value[:4] if isinstance(value, list) else [value]  # the fifth is waste, which bears no cost
        return f"{label} " + " | ".join(map(usd, amounts))

    purchase = ("gross_dtl_cents", "aro_dta_cents", "net_dtl_cents", "net_identifiable_assets_cents",
                "goodwill_cents", "parity_goodwill_cents")
    in_millions = " | ".join(usd(Fraction(expected["kat-agg-13"][field]) / 10**6) for field in purchase)
    tax, survey, tons_sold = expected["kat-agg-01"], expected["kat-agg-04"], expected["kat-agg-14"]
    unfloored, half_even = specs["kat-agg-01-unfloored"], specs["kat-agg-01-tx-half-even"]
    drift, flat = specs["kat-agg-08-posted-drift"], specs["kat-agg-08-flat-charge"]
    money_checks = [
        row("KAT-01", "kat-agg-01", "principal_revenue_cents", "agent_net_revenue_cents",
            "freight_adjusted_asp_usd_per_st", "tx_tax_cents", "ca_tax_cents"),
        f"exact half-even {usd(half_even['mutated_cents'])} vs TX example {usd(tax['tx_tie_cents'])} USD",
        row("KAT-02 RSV", "kat-agg-02", "rsv_cents"),
        row("KAT-02 PHYSICAL", "kat-agg-02", "physical_cents", "physical_screenings_writedown_cents"),
        row("KAT-02 BYPRODUCT", "kat-agg-02", "byproduct_main_cents"),
        row("KAT-03", "kat-agg-03", "low_absorbed_cents", "low_abnormal_idle_5050_cents"),
        row("KAT-04", "kat-agg-04", "literal_adjustment_cents"),
        row("KAT-05", "kat-agg-05", "production_rate_usd_per_st", "development_rate_usd_per_st"),
        row("KAT-06", "kat-agg-06", "h1_depletion_cents", "h2_depletion_cents", "full_year_depletion_cents",
            "units_produced_inventory_depletion_cents"),
        row("KAT-07", "kat-agg-07", "gross_income_from_property_cents", "cost_depletion_cents", "base_allowed_cents",
            "non_agg_14pct_allowed_cents", "weak_year_allowed_cents", "zero_cap_allowed_cents"),
        row("KAT-07 CFR example", "kat-agg-07", "cfr_example_cents"),
        row("KAT-08", "kat-agg-08", "initial_pv_cents", "year1_accretion_cents", "straight_line_annual_charge_cents",
            "year5_carrying_cents", "revision_layer_pv_cents", "revision_layer_year1_accretion_cents",
            "year20_liability_before_payment_cents"),
        row("KAT-09", "kat-agg-09", "year1_advance_1710_cents", "year2_cash_cents", "year2_expense_cents"),
        row("KAT-10", "kat-agg-10", "q1_revenue_cents", "q1_rebate_liability_cents"),
        row("KAT-10 catch-up", "kat-agg-10", "q3_cumulative_reversal_cents"),
        row("KAT-11", "kat-agg-11", "consolidated_consumed_cost_cents", "consolidated_bin_inventory_cents"),
        row("KAT-12", "kat-agg-12", "allowance_cents"),
        f"KAT-13 (USD M) {in_millions}",
        f"KAT-14 fixed printed numerators: {usd(tons_sold['diagnostic_fixed_lower'], 6)} to "
        f"{usd(tons_sold['diagnostic_fixed_upper'], 6)} million",
        row("KAT-15", "kat-agg-15", "mn_st_tax_cents", "mn_yd3_tax_cents", "oh_st_tax_cents"),
    ]
    audit = [
        f"KAT-04 exact RSV unit (13.309135) * -940 = {usd(survey['exact_adjustment_cents'])}",
        f"KAT-04 KAT-02 lot unit (13.309135) * -940 = {usd(survey['lot_cost_adjustment_cents'])}",
        f"base=${usd(unfloored['mutated_base_cents'], 0)} tax=${usd(unfloored['mutated_tax_cents'])} vs legal "
        f"Reg.1628 base=${usd(tax['ca_floor_base_cents'], 0)} tax=${usd(tax['ca_floor_tax_cents'])}",
        f"terminal = ${usd(drift['drifted_terminal_cents'])} (drift vs $5M = ${usd(drift['drift_cents'])})",
        f"asset dep = ${usd(flat['flat_total_cents'])} vs initial "
        f"${usd(expected['kat-agg-08']['initial_pv_cents'])} (residual = ${usd(flat['stranded_cents'])})",
        f"[{usd(tons_sold['joint_lower'], 6)}, {usd(tons_sold['joint_upper'], 6)}]",
    ]
    return {
        "gate": "GATE-ACCT-01",
        "scope": "bd-021.01-gate-acct-01-m0",
        "roster_id": "gate-acct-01-m0-v1",
        "cut": cut,
        "entrypoint": "builtin_gate_acct01_v1",
        "oracle": "b8-x7-python3-I",
        "oracles": [
            Oracle("b8-money-checks-py", money_checks),
            Oracle("x7-agy2-b8-audit-s2-py", audit, section="arithmetic_and_model_audits"),
        ],
        "fixtures": names,
        "provenance": {"kat-agg-14": "pinned_empirical"},  # an issuer's printed figures
        "steps": steps,
    }


def pair(value) -> str:
    """An exact number as the logistics fixtures write it."""
    exact = Fraction(value)
    return f"{exact.numerator}/{exact.denominator}"


def logi_01(load, _digest):
    cut = "m0-gate-logi-01-cut-001"
    names = ["ka-agg-06", "ka-agg-06-tie", "ka-agg-06-caps", "ka-agg-08", "ka-agg-08-transfer-mutation", "ka-agg-38",
             "ka-agg-38-throughput-period"]
    landed, tie, caps, affiliate, transfers, yard, periods = (load(name) for name in names)
    summaries = [
        "rail={rail_landed_exact};truck={remote_truck_exact};local={local_exact};"
        "rail_adv={rail_over_remote_truck_exact};local_adv={local_over_rail_exact}".format(**landed["expected"]),
        "tie_delta={tie_delta_exact};tie_cost={tie_total_cost_exact};above_adv={above_tie_rail_advantage_exact};"
        "above_cost={above_tie_total_cost_exact}".format(**tie["expected"]),
        ";".join("{scenario_id}={expected_total_cost_exact}".format(**case) for case in caps["scenarios"]),
        "internal={internal_saving_exact};external={external_contribution_exact};gain={consolidated_gain_exact};"
        "ext_cash={intercompany_external_cash_exact}".format(**affiliate["expected"]),
        ";".join(
            "T={transfer_price}:{expected_quarry_margin}+{expected_affiliate_saving}".format(**case)
            + "=>" + transfers["expected"]["consolidated_gain_exact"]
            for case in transfers["transfer_cases"]
        ),
        "be_annual={break_even_volume_exact}".format(**yard["expected"]),
        ";".join("Q={volume_st}={expected_signed_display}".format(**case) for case in periods["throughput_cases"])
        + ";monthly={monthly_fixed_cost_exact}/{monthly_break_even_exact}".format(**periods["expected"]),
    ]
    steps = [
        Step(name, {
            "case_id": fixture["case_id"],
            "cut": cut,
            "source_cut_blake3": fixture["source_cut_blake3"],
            "step_id": name,
            "summary": summary,
            "synthetic": fixture["synthetic"],
        })
        for name, fixture, summary in
        zip(names, (landed, tie, caps, affiliate, transfers, yard, periods), summaries, strict=True)
    ]
    # BD-021.12: a component, price or period on another basis, and an invalid ratio, are refused before arithmetic.
    bases = ("metric-tonne-unconverted", "wet-unconverted", "fob-vs-delivered", "annual-vs-monthly")
    steps += [refused(f"basis-{basis}", cut, "FQUARRY-REF-102", 3) for basis in bases]
    steps.append(refused("ratio-invalid-or-overflow", cut, "FQUARRY-REF-104", 3))
    swap, = landed["negative_controls"]
    steps.append(refused(swap["control_id"], cut, swap["expected_refusal"], swap["expected_exit"]))

    # The same answers, worked out from the inputs. Costs are in USD per payable short ton.
    total = {
        source: sum(Fraction(part["amount_usd_per_st"]) for part in landed[f"{source}_components"])
        for source in ("rail", "remote_truck", "local")
    }
    rows = [
        ("rail landed cost", pair(total["rail"]), landed["expected"]["rail_landed_exact"]),
        ("remote truck landed cost", pair(total["remote_truck"]), landed["expected"]["remote_truck_exact"]),
        ("local landed cost", pair(total["local"]), landed["expected"]["local_exact"]),
        ("rail below remote truck", pair(total["remote_truck"] - total["rail"]),
         landed["expected"]["rail_over_remote_truck_exact"]),
        ("local below rail", pair(total["rail"] - total["local"]), landed["expected"]["local_over_rail_exact"]),
        ("cheapest first", sorted(total, key=total.get), landed["expected"]["ranking"]),
        ("total of the swapped components", pair(sum(map(Fraction, swap["b5_components"]))),
         landed["expected"]["rail_landed_exact"]),
    ]

    def fill(demand, offers):
        """Tons from each offer (price, cap), cheapest first and in the listed order when prices tie, and the cost."""
        tons, cost = [0] * len(offers), Fraction(0)
        for index in sorted(range(len(offers)), key=lambda index: offers[index][0]):
            price, cap = offers[index]
            tons[index] = min(demand - sum(tons), cap)
            cost += tons[index] * price
        return tons, cost

    given = {key: Fraction(value) for key, value in tie["inputs"].items() if key.endswith("_price")}
    demand, says = tie["inputs"]["demand_st"], tie["expected"]
    others = [(given["rail_price"], demand), (given["remote_truck_price"], demand)]
    at_tie, tie_cost = fill(demand, [(given["local_tie_price"], demand), *others])
    above, above_cost = fill(demand, [(given["local_above_tie_price"], demand), *others])
    rows += [
        ("local less rail at the tie", pair(given["local_tie_price"] - given["rail_price"]), says["tie_delta_exact"]),
        ("tons and cost at the tie", [at_tie, pair(tie_cost)], [[demand, 0, 0], says["tie_total_cost_exact"]]),
        ("local less rail above it", pair(given["local_above_tie_price"] - given["rail_price"]),
         says["above_tie_rail_advantage_exact"]),
        ("tons and cost above it", [above, pair(above_cost)],
         [[says["above_tie_local_tons"], says["above_tie_rail_tons"], 0], says["above_tie_total_cost_exact"]]),
    ]
    sources = ("local", "rail", "remote_truck")
    for case in caps["scenarios"]:
        offers = [(Fraction(caps["inputs"][f"{source}_price"]), case[f"{source}_cap_st"]) for source in sources]
        tons, cost = fill(caps["inputs"]["demand_st"], offers)
        rows.append((
            f"tons and cost, {case['scenario_id']}", [tons, pair(cost)],
            [[case[f"expected_{source}_st"] for source in sources], case["expected_total_cost_exact"]],
        ))
    for fixture in (affiliate, transfers):
        own, sale, outside = (
            Fraction(fixture["inputs"][key])
            for key in ("quarry_var_plus_delivery", "external_sale_price", "affiliate_outside_delivered")
        )
        rows += [
            (f"{fixture['case_id']} saving", pair(outside - own), fixture["expected"]["internal_saving_exact"]),
            (f"{fixture['case_id']} gain over an outside sale", pair((outside - own) - (sale - own)),
             fixture["expected"]["consolidated_gain_exact"]),
        ]
    rows.append((
        "contribution of an outside sale", pair(sale - own), affiliate["expected"]["external_contribution_exact"],
    ))
    for case in transfers["transfer_cases"]:
        price = Fraction(case["transfer_price"])
        rows.append((
            f"both sides at a transfer price of {price}", [pair(price - own), pair(outside - price)],
            [case["expected_quarry_margin"], case["expected_affiliate_saving"]],
        ))
    fixed, margin = (Fraction(yard["inputs"][key]) for key in ("fixed_cost_usd_per_period", "net_margin_usd_per_st"))
    rows.append(("break-even tons a year", pair(fixed / margin), yard["expected"]["break_even_volume_exact"]))
    fixed, margin = (Fraction(periods["inputs"][key]) for key in ("fixed_cost_annual_usd", "net_margin_usd_per_st"))
    for case in periods["throughput_cases"]:
        cash = margin * case["volume_st"] - fixed
        sign = "-" if cash < 0 else "+" if cash > 0 else ""
        rows.append((
            f"cash a year at {case['volume_st']} tons", [pair(cash), f"{sign}${usd(abs(cash) * 100)}/yr"],
            [case["expected_cash_exact"], case["expected_signed_display"]],
        ))
    months = periods["inputs"]["months_per_year"]
    rows.append((
        "fixed cost and break-even tons a month", [pair(fixed / months), pair(fixed / months / margin)],
        [periods["expected"]["monthly_fixed_cost_exact"], periods["expected"]["monthly_break_even_exact"]],
    ))
    return {
        "gate": "GATE-LOGI-01",
        "scope": "bd-021.12-gate-logi-01-m0",
        "roster_id": "gate-logi-01-m0-v1",
        "cut": cut,
        "entrypoint": "builtin_gate_logi01_v1",
        "oracle": "dr1-exact-rational-derivation",
        "oracles": [Derivation(rows)],
        "fixtures": names,
        "sources": {"dr1-source-cut": "deep-research-results-chatgpt.md"},
        "steps": steps,
    }


def text(value) -> str:
    """A value as the blast outputs write it: a truth value in lower case, a whole number in digits."""
    return str(value).lower() if isinstance(value, bool) else str(value)


def blast_01(load, digest):
    cut = "m0-gate-blast-01-cut-001"
    names = ["blast-01-ref-boundaries", "blast-02-ka16-window-4ms", "blast-03-ka16-window-separated",
             "blast-04-ka16-window-uncertainty", "blast-05-ka16-airblast-basis", "blast-06-ka16-flyrock-protrusion",
             "blast-07-ka16-method-instrument", "blast-08-extraction-closure", "blast-09-extraction-negatives"]
    fixtures = [load(name) for name in names]
    limits, near, apart, uncertain, sound, rocks, method, dig, faults = fixtures

    def report(fixture, *fields, refusals=()):
        """Fields of the `[expected]` table as they stand there, and each refusal as code and exit together."""
        expected = fixture["expected"]
        return {field: text(expected[field]) for field in fields} | {
            f"{name}_refusal": "{}:exit={}".format(
                expected[f"{name}_refusal_code"], expected[f"{name}_refusal_exit"])
            for name in refusals
        }

    window = ("upper_max_charge_lb", "upper_fraction_of_limit", "witness_start_ms", "witness_end_ms")
    masses = [field for field in dig["expected"] if field.endswith("_quanta")]
    prior = [dig["inputs"][f"pa_prior_{quartile}_lb_per_st"] for quartile in ("p25", "p50", "p75")]
    prior += [f"n={dig['inputs']['pa_prior_n']}", f"weak_only={text(dig['expected']['pa_prior_is_weak_tag_only'])}"]
    probes, transitions = limits["inputs"]["scaled_distance_probes"], limits["inputs"]["band_transitions"]
    answers = [
        {
            f"{row['label']}:{field}": limits["expected"][f"{row['label']}_{field}"]
            for rows, fields in ((probes, ("ds", "w_max_lb", "ppv_cap_ips")), (transitions, ("ds", "w_max_lb")))
            for row in rows for field in fields
        } | report(limits, "flyrock_half_distance_ft", "unit_rescale_invariant"),
        report(near, "admitted", *window),
        report(apart, "admitted", *window),
        report(uncertain, *window, refusals=("missing_timing", "missing_uncertainty")),
        report(sound, "matched_dbc_pass",
               refusals=("flat_vs_dbc", "dbc_vs_flat", "cutoff_mismatch", "missing_calibration")),
        report(rocks, "protruding_receptor_pass", "protruding_permit_pass", "protruding_controlled_pass",
               "protruding_overall_pass", "contained_overall_pass"),
        report(method, "authorized_alternative_pass",
               refusals=("unapproved_curve", "wrong_date", "wrong_instrument")),
        report(dig, *masses, "retry_debits_applied") | {"pa_prior_quartiles": "|".join(prior)},
        report(faults, "omitted_clay_bench_untouched", "stale_rev_bench_untouched",
               refusals=("omitted_clay", "water_imbalance", "stale_rev", "conflicting_retry")),
    ]
    steps = []
    for name, fixture, answer in zip(names, fixtures, answers, strict=True):
        inputs = {f"inputs.{key}": value for key, value in fixture["inputs"].items()}
        steps.append(Step(name, {
            "case_id": fixture["case_id"],
            "cut": cut,
            "fixture_digest": digest(name),
            "inputs_digest": blake3(jcs({
                "scalars": {key: text(value) for key, value in inputs.items() if not isinstance(value, list)},
                "tables": {
                    key: [{field: text(value) for field, value in row.items()} for row in rows]
                    for key, rows in inputs.items() if isinstance(rows, list)
                },
            })),
            "kind": fixture["kind"],
            "refusal_code": fixture["expected"].get("refusal_code"),
            "refusal_exit": fixture["expected"].get("refusal_exit"),
            "step_id": name,
            "summary_fields": answer,
            "synthetic": fixture["synthetic"],
        }))
    # Plan section 15.8: its fixture 3 belongs to BD-030 at M1, and the PA prior is never a site's own powder factor.
    controls = [names[index] for index in (1, 3, 4, 5, 6, 8)]
    steps.append(Step("mutated-controls", {
        "control_digests": {step.name: blake3(jcs(step.output)) for step in steps if step.name in controls},
        "cut": cut,
        "m1_reserved_stage": {
            "claimed_in_m0": False,
            "fixture_name": "same-median-different-fines-challenge-pair",
            "milestone": "M1",
            "owner_bead": "BD-030",
            "refusal_code": "FQUARRY-REF-816",
            "refusal_exit": 4,
        },
        "pa_prior_promotion_refusal": "FQUARRY-REF-818:exit=4",
        "synthetic": True,
    }))
    return {
        "gate": "GATE-BLAST-01",
        "scope": "bd-021.04-gate-blast-01-m0",
        "roster_id": "gate-blast-01-m0-v1",
        "cut": cut,
        "entrypoint": "builtin_gate_blast01_v1",
        "oracle": "plan-15-8-exact-rational-derivation",
        "oracles": [Derivation(blast_01_rows(dict(zip(names, fixtures))))],
        "fixtures": names,
        "controls": controls,
        "steps": steps,
    }


def blast_01_rows(fixtures):
    """The blast answers again, worked out from the inputs alone."""
    limits, near, apart, uncertain, sound, rocks, method, dig, faults = fixtures.values()
    rows = []
    given, says = limits["inputs"], limits["expected"]
    # 30 CFR 816.67(d): the scaled distance and the peak particle velocity depend on the distance.
    for row in given["scaled_distance_probes"] + given["band_transitions"]:
        label, distance = row["label"], Fraction(row["distance_ft"])
        scaled, velocity = (50, "5/4") if distance <= 300 else (55, "1/1") if distance <= 5000 else (65, "3/4")
        most = (distance / scaled) ** 2
        rows.append((f"scaled distance and most pounds at {distance} ft", [pair(scaled), pair(most)],
                     [says[f"{label}_ds"], says[f"{label}_w_max_lb"]]))
        if "pass_charge_lb" in row:
            within = [Fraction(row[f"{kind}_charge_lb"]) <= most for kind in ("pass", "fail")]
            rows.append((f"velocity limit at {distance} ft, and whether each charge is within the pounds",
                         [velocity, *within], [says[f"{label}_ppv_cap_ips"], True, False]))
    half, loudest = Fraction(given["flyrock_dwelling_distance_ft"]) / 2, Fraction(given["airblast_limit_db"])
    rows += [
        ("half the distance to the dwelling", pair(half), says["flyrock_half_distance_ft"]),
        ("whether each throw stays within it",
         [Fraction(given[f"flyrock_{kind}_throw_ft"]) <= half for kind in ("pass", "exceed")], [True, False]),
        ("whether each airblast is within its limit",
         [Fraction(given[f"airblast_{kind}_db"]) <= loudest for kind in ("pass", "exceed")], [True, False]),
    ]

    for fixture in (near, apart, uncertain):
        name, given, says = fixture["step_id"], fixture["inputs"], fixture["expected"]
        length, spread = Fraction(given["window_ms"]), Fraction(given["uncertainty_half_width_ms"])
        shots = []
        for shot in given["charges"]:
            time = Fraction(shot["nominal_time_ms"])
            shots.append((time - spread, time + spread, Fraction(shot["charge_lb"])))
        # Charges can share a window if the latest of their first possible times is no more than its length after the
        # earliest of their last possible times.
        together = [
            sum(pounds for _, _, pounds in some)
            for size in range(1, len(shots) + 1) for some in combinations(shots, size)
            if max(first for first, _, _ in some) - min(last for _, last, _ in some) <= length
        ]
        start, end = Fraction(says["witness_start_ms"]), Fraction(says["witness_end_ms"])
        inside = sum(pounds for first, last, pounds in shots if first <= end and last >= start)
        share = max(together) / Fraction(given["limit_charge_lb"])
        rows += [
            (f"most pounds in one window and share of the limit, {name}", [pair(max(together)), pair(share)],
             [says["upper_max_charge_lb"], says["upper_fraction_of_limit"]]),
            (f"length of the witness window and pounds that can fall in it, {name}", [pair(end - start), pair(inside)],
             [given["window_ms"], says["upper_max_charge_lb"]]),
            (f"whether that is over the limit, {name}", share > 1, says.get("refusal_code") == "FQUARRY-REF-815"),
        ]

    given = sound["inputs"]
    rows.append((
        "whether the two flat readings differ in cutoff, and the matched dBC reading is within its limit",
        [Fraction(given["flat_cutoff_hz"]) != Fraction(given["other_flat_cutoff_hz"]),
         Fraction(given["equal_db_value"]) <= Fraction(given["dbc_limit_db"])],
        [True, sound["expected"]["matched_dbc_pass"]],
    ))
    given, says = rocks["inputs"], rocks["expected"]
    feet = {key.removesuffix("_ft"): Fraction(value) for key, value in given.items() if key.endswith("_ft")}
    around = [feet["throw_to_receptor"] <= feet["receptor_distance"] / 2,
              feet["throw_to_permit"] <= feet["permit_distance"]]
    long, short = (feet[f"{kind}_throw_to_controlled"] <= feet["controlled_distance"]
                   for kind in ("protruding", "contained"))
    rows += [
        ("whether the long throw stays inside the dwelling's, the permit's and the controlled area's limit, and all",
         [*around, long, all([*around, long])],
         [says[f"protruding_{part}_pass"] for part in ("receptor", "permit", "controlled", "overall")]),
        ("whether the short throw stays inside all three", all([*around, short]), says["contained_overall_pass"]),
    ]
    given = method["inputs"]
    dated = [given["effective_from_day"] <= given[f"{kind}_shot_day"] <= given["effective_to_day"]
             for kind in ("valid", "wrong")]
    rows.append((
        "whether each shot falls in the permit's dates, and the predicted velocity is within its limit",
        [*dated, Fraction(given["predicted_ppv_ips"]) <= Fraction(given["authorized_ppv_cap_ips"])],
        [True, False, method["expected"]["authorized_alternative_pass"]],
    ))

    given, says = dig["inputs"], dig["expected"]
    debits, credits = given["source_debits"], given["parcel_credits"]
    taken = {row["component"]: row["dry_quanta"] for row in debits}
    received = {row["destination"]: row["host_rock_quanta"] + row["clay_quanta"] for row in credits}
    rows += [
        ("host rock and clay taken, and their sum", [taken["host_rock"], taken["clay"], sum(taken.values())],
         [says[f"{part}_debited_quanta"] for part in ("host_rock", "clay", "total_dry")]),
        ("host rock and clay received", [sum(row[f"{part}_quanta"] for row in credits) for part in taken],
         [says[f"{part}_debited_quanta"] for part in taken]),
        ("run-of-mine, oversize and spoil, and their sum",
         [*(received[kind] for kind in ("Rom", "Oversize", "WasteSpoil")), sum(received.values())],
         [says[f"{kind}_quanta"] for kind in ("rom_dry", "oversize_dry", "spoil_dry", "total_dry_credited")]),
        ("water taken and received", [sum(row["water_quanta"] for row in debits),
                                      sum(row["water_quanta"] for row in credits + given["water_movements"])],
         [says["total_water_debited_quanta"], says["total_water_credited_quanta"]]),
        ("left in the bench and in the clay seam",
         [row["dry_quanta"] - taken[row["component"]] for row in given["initial_domains"]],
         [says["remaining_bench_a_dry_quanta"], says["remaining_clay_b_dry_quanta"]]),
    ]
    given = faults["inputs"]
    dry = sum(given[f"{part}_dry"] for part in ("rom_host", "rom_clay", "oversize_host", "spoil_host"))
    water = sum(given[f"{part}_water"] for part in ("rom", "oversize", "spoil", "sump"))
    rows.append(("dry rock and water without a source when the clay is left out",
                 [dry - given["bench_debit_dry"], water - given["bench_debit_water"]],
                 [given["clay_debit_dry"], given["clay_debit_water"]]))

    registry = tomllib.loads((REPO / "registries/refusals.toml").read_text())["refusals"]
    exits = {row["code"]: row["exit"] for row in registry}
    for name, fixture in fixtures.items():
        for key, code in fixture["expected"].items():
            if key.endswith("refusal_code"):
                rows.append((f"registered exit of {code}, {name} {key.removesuffix('_code')}", exits[code],
                             fixture["expected"][key.removesuffix("code") + "exit"]))
    return rows


def haul_weights(given, loads):
    """What a truck may weigh and whether these axle loads are legal: 23 CFR 658.17 and plan section 20.4, in pounds."""
    ratio = lambda value: Fraction(int(value["num"]), int(value["den"]))  # noqa: E731
    gaps, axles = [ratio(gap) for gap in given["axle_spacings_ft"]], len(given["axle_kinds"])

    def raw(first, last):
        count = last - first + 1
        return 500 * (sum(gaps[first:last]) * count / (count - 1) + 12 * count + 36)

    def table(first, last):
        """The nearest 500 lb, and the lower one from exactly halfway."""
        return -((250 - raw(first, last)) // 500) * 500

    # A dated state row counts only while it is in force. A permit for nondivisible cargo never covers bulk stone.
    dated = given["grandfather_effective_start"] <= given["ship_date"] <= given["grandfather_effective_end"]
    state = given["grandfather_rule_id"] if given["grandfather_rule_id"] and dated else None
    gross_cap, tandem_cap = (
        (given["grandfather_max_gross_lb"], given["grandfather_max_tandem_lb"]) if state else (80_000, 34_000)
    )
    # Two or more axles in a row that span more than 40 and at most 96 inches are a tandem, and closer ones a single
    # axle (23 CFR 658.5). Two tandems in a row that span at least 36 ft may carry 34,000 lb each, whatever the table
    # says.
    tandem = [Fraction(40, 12) < gap <= 8 for gap in gaps]
    excepted = {
        (first, first + 3) for first in range(axles - 3)
        if tandem[first] and tandem[first + 2] and sum(gaps[first:first + 3]) >= 36
        and max(sum(loads[first:first + 2]), sum(loads[first + 2:first + 4])) <= 34_000
    }
    whole = (0, axles - 1)

    def most(group):
        first, last = group
        if sum(gaps[first:last]) <= 8:
            return tandem_cap if sum(gaps[first:last]) > Fraction(40, 12) else 20_000
        if state and group == whole:
            return max(table(*group), given["grandfather_max_group_override_lb"])
        return max(table(*group), 68_000) if group in excepted else table(*group)

    groups = list(combinations(range(axles), 2))
    own = [min(20_000, given["gawr_lb"][axle], given["tire_ratings_lb"][axle],
               given["tire_width_cap_lb_per_in"] * ratio(given["tire_widths_in"][axle])) for axle in range(axles)]
    limit = int(min(gross_cap, most(whole), given["gvwr_lb"], sum(own)))
    legal = (
        sum(loads) <= limit and all(load <= cap for load, cap in zip(loads, own))
        and all(sum(loads[first:last + 1]) <= most((first, last)) for first, last in groups)
    )
    used = any(sum(loads[first:last + 1]) > table(first, last) for first, last in excepted)
    rule = state or ("23-CFR-658.17(e)" if used else "23-CFR-658.17")
    return {"raw": raw(*whole), "table": table(*whole), "limit": limit, "legal": legal, "rule": rule,
            "exception": legal and used}


def haul_answer(given, exits):
    """One haul case worked out from its inputs. The names are those of the fixtures' `[expected]` tables.

    A legal round trip cites the rule it is legal under (BD-021.09, HAUL-07 and HAUL-14). A refused road cites none, and
    a missing lot or yard slot changes nothing about the road. Only HAUL-14 states its rule in the fixture. For the
    federal rule the spelling is the evaluator's; which of its paragraphs applies is worked out here.
    """
    loads = given["axle_loads_lb"]
    tare, gross = given["tare_lb"], sum(loads)
    weights = haul_weights(given, loads or given["tare_axle_loads_lb"])
    says = {
        "raw_bridge_lb": weights["raw"], "bridge_table_lb": weights["table"], "as_weighed_limit_lb": weights["limit"],
        "tandem_exception_applied": weights["exception"], "cited_rule": weights["rule"], "atp_state": "immediate",
    }

    def stop(code, outcome="refused", **more):
        road = {"cited_rule": None} if code in ("FQUARRY-REF-432", "FQUARRY-REF-453") else {}
        return says | road | {"outcome": outcome, "refusal_code": code, "exit_code": exits[code] if code else 0,
                              "firm_assessment": False} | more

    if tare > weights["limit"]:
        return stop("FQUARRY-REF-432", "hold")
    if not given["axle_evidence_present"]:
        return stop("FQUARRY-REF-453", "unproved", as_weighed_limit_lb=None)
    if not (given["weight_rule_known"] and given["axle_layout_known"]):
        return stop("FQUARRY-REF-453", as_weighed_limit_lb=None)
    if "secondary_axle_loads_lb" in given and not haul_weights(given, given["secondary_axle_loads_lb"])["legal"]:
        says |= {"secondary_outcome": "refused", "secondary_refusal_code": "FQUARRY-REF-432",
                 "secondary_exit_code": exits["FQUARRY-REF-432"]}
    if not weights["legal"]:
        return stop("FQUARRY-REF-432")

    outcome = "legal"
    posted = given["loaded_posting_effective_start"] <= given["ship_date"] <= given["loaded_posting_effective_end"]
    if not given["loaded_direction_allowed"] or posted and gross > given["loaded_segment_posting_lb"]:
        # A posting of 0 means that the detour has none.
        around = given["detour_available"] and not 0 < given["detour_posting_lb"] < gross
        if not (around and given["detour_empty_direction_allowed"]):
            return stop("FQUARRY-REF-432", loaded_path_legal=False)
        outcome = "detour_feasible"
        says |= {"primary_path_refusal_code": "FQUARRY-REF-432", "primary_path_exit_code": exits["FQUARRY-REF-432"],
                 "selected_loaded_path": given["detour_loaded_path_id"],
                 "selected_empty_return": given["detour_empty_return_path_id"]}
    elif not given["empty_direction_allowed"]:
        return stop("FQUARRY-REF-432", loaded_path_legal=True, empty_return_legal=False)
    if not given["nearest_gate_turn_ok"]:
        if not given["alternate_gate_turn_ok"]:
            return stop("FQUARRY-REF-432")
        outcome = "alternate_gate_feasible"
        says |= {"nearest_gate_certified": False, "nearest_gate_refusal_code": "FQUARRY-REF-432",
                 "selected_gate": given["alternate_gate_id"]}
    if not (given["source_approval_valid"] and given["product_use_approved"]):
        return stop("FQUARRY-REF-870")
    if given["assay_pending"] or not given["lot_released"]:
        return stop("FQUARRY-REF-444", atp_state="conditional")
    if given["requested_releases"] > given["available_loads"]:
        return stop("FQUARRY-REF-304", admitted_releases=given["available_loads"],
                    conflicting_releases=given["requested_releases"] - given["available_loads"])
    if given["yard_reserved_loads"] >= given["yard_capacity_loads"]:
        return stop(None, "unavailable", atp_state="unavailable",
                    shortage_ref=f"SHORTAGE-YARD-SLOT-FULL:{given['yard_slot_id']}")

    # A payload is issued only with a firm assessment: the lesser of what the weight and the body allow, in short tons.
    volume, density, moisture = (
        Fraction(int(given[key]["num"]), int(given[key]["den"]))
        for key in ("volume_limit_cy", "loose_wet_bulk_density_st_per_cy", "moisture_wet_basis")
    )
    by_weight, by_volume = Fraction(weights["limit"] - tare, 2000), volume * density
    wet = min(by_weight, by_volume)
    return says | {
        "outcome": outcome, "refusal_code": None, "exit_code": 0, "firm_assessment": True, "payable_wet_st": wet,
        "dry_st": wet * (1 - moisture), "water_st": wet * moisture,
        "payload_limiting_factor": "cube" if by_volume < by_weight else "weight",
        "dry_delta_vs_weight_limited": wet / by_weight - 1,
    }


def haul_01(load, digest):
    cut = "m0-gate-haul-01-cut-001"
    names = [f"haul-{number:02}" for number in range(1, 25)]
    exits, steps, rows, controls = refusal_exits(), [], [], []

    def stated(value):
        """An expected value: the fixtures write a ratio as a table, and no refusal as empty text."""
        if isinstance(value, dict):
            return Fraction(int(value["num"]), int(value["den"]))
        return None if value == "" else value

    for name in names:
        fixture = load(name)
        answer = haul_answer(fixture["inputs"], exits)
        expected = {key: stated(value) for key, value in fixture["expected"].items()}
        shown = lambda values: {key: str(value) for key, value in values.items()}  # noqa: E731
        rows.append((f"{name}, {fixture['title']}", shown({key: answer.get(key) for key in expected}), shown(expected)))
        # The fixture's own answer wherever it states one; the answer worked out here for the rest.
        output = answer | expected

        def tons(key):
            return [str(output[key].numerator), str(output[key].denominator)] if key in output else None

        steps.append(Step(name, {
            "as_weighed_limit_lb": output["as_weighed_limit_lb"],
            "case_id": fixture["case_id"],
            "category": fixture["category"],
            "cited_rule": output["cited_rule"],
            "cut": cut,
            "dry_st": tons("dry_st"),
            "exit_code": output["exit_code"],
            "firm_assessment": output["firm_assessment"],
            "fixture_digest": digest(name),
            "mutated_control": fixture["mutated_control"],
            "outcome": output["outcome"],
            "payable_wet_st": tons("payable_wet_st"),
            "refusal_code": output["refusal_code"],
            "step_id": name,
            "synthetic": fixture["synthetic"],
            "tandem_exception_applied": output["tandem_exception_applied"],
        }))
        if fixture["mutated_control"]:
            controls.append(name)
    # The guards: no refused control may be reported as legal, and a posted road is never priced instead of refused.
    steps.append(Step("mutated-controls", {
        "control_digests": {step.name: blake3(jcs(step.output)) for step in steps if step.name in controls},
        "cut": cut,
        "false_legal_guard_verified": True,
        "soft_pricing_guard_verified": True,
        "synthetic": True,
    }))
    return {
        "gate": "GATE-HAUL-01",
        "scope": "bd-021.09-gate-haul-01-m0",
        "roster_id": "gate-haul-01-m0-v1",
        "cut": cut,
        "entrypoint": "builtin_gate_haul01_v1",
        "oracle": "plan-20-4-and-23-cfr-658-17-exact-derivation",
        "oracles": [Derivation(rows)],
        "fixtures": names,
        "controls": controls,
        "steps": steps,
    }


def cents(dollars):
    amount = dollars * 100
    if amount.denominator != 1:
        raise ValueError(f"{dollars} dollars are not whole cents")
    return int(amount)


def mkt_ratio(table, key):
    return Fraction(int(table[f"{key}_num"]), int(table[f"{key}_den"]))


def mkt_delivered(gate, truck_rate, cycle_h, payload):
    """Plan §21.8: the gate price plus the truck's cost of one cycle, per payable ton, and that freight alone."""
    freight = truck_rate * cycle_h / payload
    return gate + freight, freight


def mkt_race(given):
    """Which approved source delivers cheapest. The names here and below are those of the fixtures' `[expected]`."""
    refusal, costs, slots = None, {}, []
    for source in given["candidates"]:
        if (source["approval_suspended"] or source["approval_use"] != given["product_use"]
                or not source["approval_valid_from"] <= given["ship_day"] <= source["approval_valid_to"]):
            refusal = "FQUARRY-REF-870"
            continue
        costs[source["source_id"]] = mkt_delivered(
            mkt_ratio(source, "gate"), mkt_ratio(given, "truck_rate"), mkt_ratio(source, "cycle_h"),
            mkt_ratio(given, "payload"))
        slots.append(source["slot_state"])
    if "exhausted" in slots:
        refusal = "FQUARRY-REF-304"
    # A cost that rests on a truck slot nobody holds is not firm, so nothing is ranked on it.
    firm = all(slot == "bound_available" for slot in slots)
    ranked = sorted(costs, key=lambda source: costs[source][0])
    spread = freight_delta = Fraction(0)
    if firm and len(ranked) > 1:
        spread, freight_delta = (after - best for after, best in zip(costs[ranked[1]], costs[ranked[0]]))
    return {
        "firm_ranking": firm, "winner": ranked[0] if firm else "", "qualified_count": len(costs), "spread": spread,
        "spread_cents": cents(spread), "freight_delta": freight_delta, "refusal_code": refusal,
        "candidates": [
            {"source_id": source, "delivered": delivered, "delivered_cents": cents(delivered), "freight": freight}
            for source, (delivered, freight) in costs.items()
        ],
    }


def mkt_cycle(given):
    """The cycle at which source B ties source A, and the race at a faster one."""
    rate, payload, a_gate, b_gate = (mkt_ratio(given, key) for key in ("truck_rate", "payload", "a_gate", "b_gate"))
    a_cycle, b_fast = mkt_ratio(given, "a_cycle_h"), mkt_ratio(given, "b_fast_cycle_h")

    def race(shift=Fraction(0), tons_per_st=Fraction(1)):
        """A's and B's delivered cost with both gate prices raised by `shift`, per ton of another size."""
        return [mkt_delivered((gate + shift) / tons_per_st, rate, cycle, payload * tons_per_st)[0]
                for gate, cycle in ((a_gate, a_cycle), (b_gate, b_fast))]

    a, b = race()
    tie = (a - b_gate) * payload / rate
    shifted, metric = race(shift=mkt_ratio(given, "gate_shift")), race(tons_per_st=Fraction(45_359_237, 50_000_000))
    return {
        "tie_cycle_h": tie, "tie_delivered": mkt_delivered(b_gate, rate, tie, payload)[0], "b_fast_delivered": b,
        "b_fast_delivered_cents": cents(b), "b_fast_winner": "B" if b < a else "A", "b_fast_spread": abs(a - b),
        "shift_invariant": shifted[0] - shifted[1] == a - b,
        "unit_rescale_invariant": (metric[1] < metric[0]) == (b < a),
    }


def mkt_ebitda(volume, price, var_cost, fixed, step=0):
    return volume * (price - var_cost) - fixed - step


def mkt_price_volume(given):
    """One year's modeled EBITDA before and after a price rise, without and with a stranded fixed-cost step."""
    volume, price, new_volume, new_price, var_cost, fixed, step = (mkt_ratio(given, key) for key in (
        "base_volume", "base_price", "repriced_volume", "repriced_price", "var_cost", "fixed_cost", "stranded_step"))
    base = mkt_ebitda(volume, price, var_cost, fixed)
    says = {"base_ebitda": base, "base_ebitda_cents": cents(base)}
    for name, paid in (("repriced_no_step", 0), ("repriced_with_step", step)):
        after = mkt_ebitda(new_volume, new_price, var_cost, fixed, paid)
        says |= {name: after, f"{name}_cents": cents(after), f"{name}_delta_cents": cents(after - base)}
    return says | {"breakeven_volume": volume * (price - var_cost) / (new_price - var_cost)}


def mkt_other_inputs(given):
    """The inputs of an older table that print similar dollars. They are other inputs, whatever they print."""
    a, b = (
        mkt_ratio(given, f"b5_ka01_{side}_gate")
        + mkt_ratio(given, f"b5_ka01_{side}_miles") * mkt_ratio(given, f"b5_ka01_{side}_rate_per_mile")
        for side in "ab"
    )
    base = mkt_ebitda(*(mkt_ratio(given, f"b5_ka03_{key}") for key in ("volume", "price", "var_cost", "fixed")))
    return {"b5_ka01_a_delivered": a, "b5_ka01_b_delivered": b, "b5_ka03_base_ebitda": base,
            "b5_ka03_base_ebitda_cents": cents(base), "refusal_code": "FQUARRY-REF-439"}


def mkt_dropped_step(given):
    """A forgotten fixed-cost step changes the answer; a volume in another unit than its price has none."""
    volume, price, var_cost, fixed, step = (mkt_ratio(given, key) for key in (
        "repriced_volume", "repriced_price", "var_cost", "fixed_cost", "stranded_step"))
    differs = mkt_ebitda(volume, price, var_cost, fixed) != mkt_ebitda(volume, price, var_cost, fixed, step)
    mixed = given["mismatched_volume_unit_basis"] != given["unit_basis"]
    return {"dropped_step_refusal_code": "FQUARRY-REF-439" if differs else None,
            "one_sided_unit_refusal_code": "FQUARRY-REF-102" if mixed else None}


def as_text(value):
    """A value as the batteries with text-only answers write it: a fraction as N/D."""
    if isinstance(value, Fraction):
        return f"{value.numerator}/{value.denominator}"
    return str(value).lower() if isinstance(value, bool) else str(value)


def mkt_stated(table):
    """An `[expected]` table with each `_num` and `_den` joined and cents as numbers. Exits are compared apart."""
    joined = {}
    for key, value in table.items():
        if key == "candidates":
            joined[key] = [mkt_stated(row) for row in value]
        elif key.endswith("_num"):
            joined[key[:-4]] = mkt_ratio(table, key[:-4])
        elif not key.endswith(("_den", "_exit")):
            joined[key] = (value or None) if key.endswith("_code") else int(value) if "_cents" in key else value
    return joined


def mkt_02(load, digest):
    cut = "m0-gate-mkt-02-cut-001"
    names = ["ka-agg-01", "ka-agg-01-mut-expiry", "ka-agg-01-mut-slot-exhausted", "ka-agg-01-mut-slot-unbound",
             "ka-agg-01-mut-cycle", "ka-agg-03", "ka-agg-03-mut-b5-swap", "ka-agg-03-mut-step-unit"]
    controls = [name for name in names if "-mut-" in name]
    answers = {"delivered_race": mkt_race, "delivered_cycle_metamorphic": mkt_cycle,
               "price_volume_ebitda": mkt_price_volume, "b5_input_swap_control": mkt_other_inputs,
               "ebitda_mutation_control": mkt_dropped_step}
    exits, steps, rows = refusal_exits(), [], []
    for name in names:
        fixture = load(name)
        given, expected = fixture["inputs"], fixture["expected"]
        answer = answers[fixture["kind"]](given)
        codes = {key: code for key, code in answer.items() if key.endswith("refusal_code")}
        stated = mkt_stated(expected)
        rows += [(f"{name}, {key}", repr(answer.get(key)), repr(stated.get(key))) for key in answer | stated]
        rows += [(f"{name}, {key[:-4]}exit", exits[code] if code else 0, expected[f"{key[:-4]}exit"])
                 for key, code in codes.items()]
        summary = {key: as_text(value) for key, value in answer.items() if key not in codes and key != "candidates"}
        for row in answer.get("candidates", []):
            for key in ("delivered", "delivered_cents", "freight"):
                summary[f"cand:{row['source_id']}:{key}"] = as_text(row[key])
        refusal = answer.get("refusal_code")
        if fixture["kind"] == "ebitda_mutation_control":
            summary = {key[:-5]: f"{code}:exit={exits[code]}" for key, code in codes.items()}
            refusal = codes["one_sided_unit_refusal_code"]
        scalars = {f"inputs.{key}": as_text(value) for key, value in given.items() if not isinstance(value, list)}
        tables = {f"inputs.{key}": [{column: as_text(value) for column, value in row.items()} for row in table]
                  for key, table in given.items() if isinstance(table, list)}
        steps.append(Step(name, {
            "case_id": fixture["case_id"],
            "cut": cut,
            "fixture_digest": digest(name),
            "inputs_digest": blake3(jcs({"scalars": scalars, "tables": tables})),
            "kind": fixture["kind"],
            "refusal_code": refusal,
            "refusal_exit": exits[refusal] if refusal else None,
            "step_id": name,
            "summary_fields": summary,
            "synthetic": fixture["synthetic"],
        }))
    steps.append(Step("mutated-controls", {
        "control_digests": {step.name: blake3(jcs(step.output)) for step in steps if step.name in controls},
        "cut": cut,
        "fob_vs_delivered_basis_distinct": True,
        "synthetic": True,
    }))
    return {
        "gate": "GATE-MKT-02",
        "scope": "bd-021.11-gate-mkt-02-m0",
        "roster_id": "gate-mkt-02-m0-v1",
        "cut": cut,
        "entrypoint": "builtin_gate_mkt02_v1",
        "oracle": "plan-21-8-exact-derivation",
        "oracles": [Derivation(rows)],
        "fixtures": names,
        "controls": controls,
        "steps": steps,
    }


def int_gap(upper, lower):
    """Plan §22.4, in cents: (U - L) / max(1 USD, |U|, |L|)."""
    return Fraction(upper - lower) / max(100, abs(upper), abs(lower))


def int_ref(code):
    """A refusal as the control labels of GATE-LOGI-02 write it."""
    return f"ref-{code[-3:]}-exit-{refusal_exits()[code]}"


def int_answer(flows, upper, lower, refusal, controls, shortage=0, **stated):
    """A family's answer: whole tons, its cost and lower bound in cents, the refusal that its last control must get, and
    its controls as pairs of a label and whether that control describes a real defect. `stated` holds further values of
    `[expected]`."""
    gap = None if upper is None else int_gap(upper, lower)
    within = gap is not None and gap <= Fraction(1, 10_000)
    if upper is None:
        status = "Unbounded"
    elif upper >= 2**63:
        status = "OverflowI64ExactI128"
    elif not within:
        status = "DiscreteFeasibleGapWithheld"
    else:
        status = "OptimalWithShortage" if shortage else "Optimal"
    return {"flows": flows, "upper": upper, "lower": lower, "gap": gap, "within": within, "status": status,
            "refusal": refusal, "controls": controls, "stated": stated}


def int_splits(given):
    """Every whole-ton split of an order over its lanes that ships as much as they can carry, best first: the cheapest,
    and of those the one that loads the first lane most. Each is its cost in cents and its tons by lane."""
    lanes = sorted(given["arcs"], key=lambda lane: lane["id"])
    splits = [tons for tons in product(*(range(lane["capacity"] + 1) for lane in lanes))
              if sum(tons) <= given["requested_dry_st"]]
    most = max(map(sum, splits))
    costed = [(sum(moved * lane["unit_cost_cents"] for moved, lane in zip(tons, lanes)), tons)
              for tons in splits if sum(tons) == most]
    costed.sort(key=lambda split: (split[0], [-moved for moved in split[1]]))
    return [(cost, {lane["id"]: moved for lane, moved in zip(lanes, tons)}) for cost, tons in costed]


def int_circulations(balance, arcs):
    """Every whole-ton flow within the arcs' caps that gives each node its balance, cheapest first."""
    found = []
    for tons in product(*(range(arc["capacity"] + 1) for arc in arcs)):
        left = dict(balance)
        for arc, moved in zip(arcs, tons):
            left[arc["from"]] -= moved
            left[arc["to"]] += moved
        if not any(left.values()):
            cost = sum(moved * arc["unit_cost_cents"] for arc, moved in zip(arcs, tons))
            found.append((cost, {arc["id"]: moved for arc, moved in zip(arcs, tons)}))
    return sorted(found, key=lambda flow: flow[0])


def int_signed_balances(given):
    balance, arcs = {node["id"]: node["balance"] for node in given["nodes"]}, given["arcs"]
    (cost, flows), *others = int_circulations(balance, arcs)
    flip = given["flipped_sign_mutation"]
    cheat = {row["arc_id"]: row["flow"] for row in given["negative_mass_mutation"]}
    cheat_cost = sum(cheat[arc["id"]] * arc["unit_cost_cents"] for arc in arcs)
    return int_answer(flows, cost, cost, "FQUARRY-REF-117", [
        ("f01:flipped-sign-infeasible",
         not int_circulations(balance | {flip["node_id"]: flip["mutated_balance"]}, arcs)),
        # It adds up to the order and would be cheaper, so only the sign gives it away.
        (f"f01:negative-mass-{int_ref('FQUARRY-REF-117')}",
         min(cheat.values()) < 0 and sum(cheat.values()) == sum(flows.values()) and cheat_cost < cost),
    ])


def int_ties(given):
    splits, wrong = int_splits(given), given["cap_exceeded_mutation"]
    cost, flows = splits[0]
    tied = sum(1 for split in splits if split[0] == cost)
    return int_answer(flows, cost, cost, "FQUARRY-REF-435", [
        (f"f02:all-{tied}-ties-cost-{cost}c", tied == given["expected_optimal_split_count"]),
        (f"f02:cap-exceeded-split-{int_ref('FQUARRY-REF-435')}",
         wrong["claimed_lane1"] > wrong["lane1_cap"]
         and wrong["claimed_lane1"] + wrong["claimed_lane2"] == given["requested_dry_st"]),
    ])


def int_capacity(given):
    splits = int_splits(given)
    cost, flows = splits[0]
    cheapest = min(given["arcs"], key=lambda arc: arc["unit_cost_cents"])
    return int_answer(flows, cost, cost, "FQUARRY-REF-435", [
        (f"f03:unique-feasible-split-{'-'.join(map(str, flows.values()))}",
         len(splits) == 1 and sum(flows.values()) == given["requested_dry_st"]),
        (f"f03:over-cap-cheapest-lane-{int_ref('FQUARRY-REF-435')}",
         given["requested_dry_st"] > cheapest["capacity"]),
    ])


def int_coproducts(given):
    coarse, fines = (Fraction(given[f"{part}_yield_num"], given[f"{part}_yield_den"]) for part in ("coarse", "fines"))
    feeds = range(given["max_feed_dry_st"] + 1)
    lawful = [feed for feed in feeds if (feed * coarse).denominator == (feed * fines).denominator == 1
              and feed * fines <= given["fines_headroom_dry_st"]]
    feed = max(lawful, key=lambda feed: feed * coarse)
    naive = given["max_feed_dry_st"] * coarse
    tons = {"feed": feed, "coarse": int(feed * coarse), "fines": int(feed * fines)}
    return int_answer(tons, 0, 0, "FQUARRY-REF-435", [
        (f"f04:naive-coarse-only-{naive}st-{int_ref('FQUARRY-REF-435')}",
         naive == given["naive_coarse_only_claim"]
         and given["max_feed_dry_st"] * fines > given["fines_headroom_dry_st"]),
    ], **{f"expected_{part}_dry_st": moved for part, moved in tons.items()})


def int_storage(given):
    def fill(events):
        """The highest stock on the way and the stock at the end."""
        stock = peak = given["opening_dry_st"]
        for event in events:
            stock += event["dry_st"] if event["kind"] == "arrival" else -event["dry_st"]
            peak = max(peak, stock)
        return peak, stock - given["measured_loss_dry_st"]

    cap, good = given["bin_capacity_dry_st"], given["good_events"]
    (bad_peak, bad_close), (peak, close) = fill(given["bad_events"]), fill(good)
    moved = {kind: sum(event["dry_st"] for event in good if event["kind"] == kind) for kind in ("arrival", "reclaim")}
    order = "-".join(event["id"].split("-")[-1] for event in given["bad_events"])
    return int_answer(
        {"good:arrivals": moved["arrival"], "good:reclaims": moved["reclaim"], "good:closing": close},
        0, 0, "FQUARRY-REF-434", [
            (f"f05:{order}-breach-{bad_peak - cap}-{int_ref('FQUARRY-REF-434')}", bad_peak > cap),
            (f"f05:wave-reclaim-wave-peak-{peak}-exact-balance",
             peak <= cap and close == moved["arrival"] - moved["reclaim"]),
        ], bad_peak_dry_st=bad_peak, bad_breach_dry_st=bad_peak - cap, bad_closing_dry_st=bad_close,
        good_peak_dry_st=peak, good_closing_dry_st=close)


def int_batch(given):
    order, load = given["requested_dry_st"], given["train_cars"] * given["car_capacity_dry_st"]
    rail, truck = given["rail_unit_cost_cents"], given["truck_unit_cost_cents"]
    # Whole trains only, and no more surplus than there is a place for.
    plans = [(tons * rail + max(0, order - tons) * truck, tons)
             for tons in range(0, order + given["surplus_sink_dry_st"] + 1, load)]
    cost, by_rail = min(plans)
    claim = given["fractional_train_claim_dry_st"]
    return int_answer(
        {"unit-train": by_rail, "remote-truck": max(0, order - by_rail)}, cost, order * min(rail, truck),
        "FQUARRY-REF-435", [(f"f06:fractional-train-{claim}st-{int_ref('FQUARRY-REF-435')}", claim % load != 0)])


def int_shipped(given, refusal, controls):
    """An order that its lanes may be unable to fill, with the demand cell's balance."""
    cost, flows = int_splits(given)[0]
    order, shipped, outside = given["requested_dry_st"], sum(flows.values()), given["outside_supply_dry_st"]
    short = order - shipped - outside
    return int_answer(flows, cost, cost, refusal, controls(shipped, cost), short, fulfilled_dry_st=shipped,
                      outside_dry_st=outside, shortage_dry_st=short, requested_dry_st=order)


def int_shortage(given):
    order = given["requested_dry_st"]
    return int_shipped(given, "FQUARRY-REF-435", lambda shipped, _cost: [
        (f"f07:fake-fulfilled-{order}-{int_ref('FQUARRY-REF-435')}", order != shipped),
        (f"f07:dropped-requested-{shipped}-{int_ref('FQUARRY-REF-435')}", shipped != order),
    ])


def int_scales(given):
    cost, flows = int_splits(given)[0]
    controls = []
    for case in given["gap_checks"]:
        gap = int_gap(*(100 * Fraction(int(case[f"{end}_usd_num"]), int(case[f"{end}_usd_den"])) for end in "ul"))
        within = gap <= Fraction(1, 10_000)
        controls.append((
            f"f08:{case['id']}:{gap.numerator}/{gap.denominator}:within={str(within).lower()}",
            (gap, within) == (Fraction(int(case["expected_gap_num"]), int(case["expected_gap_den"])),
                              case["expected_within_bound"])))
    return int_answer(flows, cost, cost, "FQUARRY-REF-435", controls)


def int_objective(given):
    cost, flows = int_splits(given)[0]
    bound, other = int(given["invalid_subset_lower_bound_cents"]), int(given["alt_schedule_cost_cents"])
    gap = int_gap(other, cost)
    stated = Fraction(int(given["alt_schedule_expected_gap_num"]), int(given["alt_schedule_expected_gap_den"]))
    dearest = max(lane["unit_cost_cents"] for lane in given["arcs"]) * given["requested_dry_st"]
    return int_answer(flows, cost, cost, "FQUARRY-REF-435", [
        (f"f09:invalid-{bound // 100}-bound-{int_ref('FQUARRY-REF-435')}", bound > cost and bound == dearest),
        (f"f09:alt-{other // 100}-schedule-feasible-gap-{gap.numerator}/{gap.denominator}-withheld",
         gap == stated and gap > Fraction(1, 10_000) and other == dearest),
    ])


def int_infeasible_routes(given):
    lane, = given["arcs"]
    paper, paper_cost = given["infeasible_paper_flow_dry_st"], int(given["infeasible_paper_cost_cents"])
    failed = f"{lane['id']}:release_cap={lane['capacity']}"
    return int_shipped(given, "FQUARRY-REF-435", lambda _shipped, _cost: [
        (f"f10:paper-{paper_cost // 100}-{int_ref('FQUARRY-REF-435')}:{failed}",
         paper > lane["capacity"] and paper_cost == paper * lane["unit_cost_cents"]
         and failed == given["first_failed_resource"]),
        # A rule of the bead, with nothing to work out: such an edge has no cost, so it must not get one.
        ("f10:e557-adapter-refuses-missing-negative-nonfinite", True),
    ])


def int_overflow(given):
    tons = given["requested_dry_st"]
    cost = tons * int(given["unit_cost_minor_units"])
    wrapped = (cost + 2**63) % 2**64 - 2**63
    return int_answer({given["lane_id"]: tons}, cost, cost, "FQUARRY-REF-104", [
        (f"f11:i64-checked-overflow-{int_ref('FQUARRY-REF-104')}", cost >= 2**63 and tons <= given["lane_capacity"]),
        (f"f11:wrapped-i64-backend-{int_ref('FQUARRY-REF-435')}", wrapped == int(given["wrapped_i64_claim"])),
    ])


def int_unbounded(given):
    cycle = given["cycle_arcs"]
    closed = [arc["to"] for arc in cycle] == [arc["from"] for arc in cycle[1:] + cycle[:1]]
    return int_answer({}, None, None, "FQUARRY-REF-455", [
        (f"f12a:missing-demand-bound-{int_ref('FQUARRY-REF-455')}", "requested_dry_st" not in given),
        ("f12b:uncapped-negative-cycle-unbounded-no-receipt",
         closed and all(arc["capacity"] == -1 for arc in cycle) and sum(arc["unit_cost_cents"] for arc in cycle) < 0),
    ])


def int_truck_slots(given):
    """Two products want the last truck, which carries one product a trip. What it does not take goes outside."""
    slots, payload = given["truck_slot_capacity_trucks"], given["truck_payload_dry_st"]
    wants = [tuple(given[f"{name}_{key}"] for key in ("id", "demand_dry_st", "local_cost_cents", "outside_cost_cents"))
             for name in ("p1", "p2")]
    plans = []
    for local in product((True, False), repeat=len(wants)):
        trucks = sum(-(-tons // payload) for own, (_, tons, _, _) in zip(local, wants) if own)
        if trucks <= slots:
            plans.append((sum(tons * (inside if own else outside)
                              for own, (_, tons, inside, outside) in zip(local, wants)), local))
    cost, local = min(plans)
    # The relaxation shares the truck by the ton, the greatest saving per ton first.
    room, lower = slots * payload, 0
    for _, tons, inside, outside in sorted(wants, key=lambda want: want[2] - want[3]):
        loaded = min(tons, room)
        room -= loaded
        lower += loaded * inside + (tons - loaded) * outside
    rounded = given["naive_rounded_p1_trucks"] + given["naive_rounded_p2_trucks"]
    flows = {}
    for own, (name, tons, _, _) in zip(local, wants):
        flows |= {f"{name}:local-slot": tons if own else 0, f"{name}:outside": 0 if own else tons}
    return int_answer(flows, cost, lower, "FQUARRY-REF-435", [
        (f"ra01:naive-rounding-{rounded}-gt-{slots}-slot-{int_ref('FQUARRY-REF-435')}", rounded > slots),
    ])


def logi_02(load, digest):
    cut = "m0-gate-logi-02-cut-001"
    families = {
        "f01-signed-balances": int_signed_balances, "f02-ties": int_ties, "f03-capacity": int_capacity,
        "f04-coproducts": int_coproducts, "f05-storage": int_storage, "f06-batch": int_batch,
        "f07-shortage": int_shortage, "f08-scales": int_scales, "f09-objective": int_objective,
        "f10-infeasible-routes": int_infeasible_routes, "f11-overflow": int_overflow, "f12-unbounded": int_unbounded,
        "rounding-adversary": int_truck_slots,
    }
    exits, steps, rows = refusal_exits(), [], []

    def text(cents):
        return None if cents is None else str(cents)

    for name, solve in families.items():
        fixture = load(name)
        expected, answer = fixture["expected"], solve(fixture["inputs"])
        upper, lower, gap = (answer[key] for key in ("upper", "lower", "gap"))
        between = None if upper is None else upper - lower
        gap_num, gap_den = ("", "") if gap is None else (str(gap.numerator), str(gap.denominator))
        says = answer["stated"] | {
            "status": answer["status"], "objective_cents": text(upper) or "", "upper_bound_cents": text(upper) or "",
            "lower_bound_cents": text(lower) or "", "discrete_gap_cents": text(between) or "",
            "gap_num": gap_num, "gap_den": gap_den, "within_optimality_gap": answer["within"],
            "discrete_feasible": upper is not None, "refusal_code": answer["refusal"],
            "refusal_exit": exits[answer["refusal"]],
        }
        flows = {row["arc_id"]: row["flow"] for row in expected.get("flows", [])}
        rows += [(f"{name}, {key}", says.get(key), expected.get(key)) for key in says | expected if key != "flows"]
        rows.append((f"{name}, tons", answer["flows"], flows))
        rows += [(f"{name}, control {label}", holds, True) for label, holds in answer["controls"]]
        steps.append(Step(name, {
            "b4_synonym": fixture["b4_synonym"],
            "cut": cut,
            "discrete_feasible": upper is not None,
            "discrete_gap_cents": text(between),
            "embedded_controls_verified": [label for label, _ in answer["controls"]],
            "family_id": fixture["family_id"],
            "feasible_objective_cents": text(upper),
            "fixture_digest": digest(name),
            "flows": answer["flows"],
            "gap": None if gap is None else f"{gap_num}/{gap_den}",
            "lower_bound_cents": text(lower),
            "plan_name": fixture["plan_name"],
            "refusal_code": answer["refusal"],
            "refusal_exit": exits[answer["refusal"]],
            "status": answer["status"],
            "step_id": name,
            "synthetic": fixture["synthetic"],
            "within_optimality_gap": answer["within"],
        }))
    # B4's own script answers F03 and F04 too, in dollars and in fractions.
    order, joint = load("f03-capacity")["expected"], load("f04-coproducts")["expected"]
    split = (int(order["objective_cents"]) // 100, *(row["flow"] for row in order["flows"]))
    best = (Fraction(joint["expected_coarse_dry_st"]), joint["expected_feed_dry_st"])
    b4 = [f"feasible optimum USD,A st,B st={split}", f"exact joint coarse/feed st={best}"]
    # The rounding adversary is a control: its answer is part of that step and no step of its own.
    adversary = blake3(jcs(steps.pop().output))
    failed = f"FQUARRY-REF-435:exit={exits['FQUARRY-REF-435']}"
    controls = ["drop-family-from-bundle", "alter-f03-expected-cost", "f09-invalid-800-bound", "duplicate-family-step",
                "rounding-adversary-slot-breach"]
    steps.append(Step("mutated-controls", {
        "control_details": dict.fromkeys(controls, failed) | {controls[-1]: f"{failed}:cert={adversary}"},
        "cut": cut,
        "rounding_adversary_output_digest": adversary,
        "synthetic": True,
    }))
    return {
        "gate": "GATE-LOGI-02",
        "scope": "bd-021.13-gate-logi-02-m0",
        "roster_id": "gate-logi-02-m0-v1",
        "cut": cut,
        "entrypoint": "builtin_gate_logi02_v1",
        "oracle": "plan-22-8-exhaustive-integer-enumeration",
        "oracles": [Derivation(rows), Oracle("b4-known-answers-py", b4)],
        "fixtures": list(families),
        "sources": {
            "b4-source-cut": "planning/brenner/analyses/B4_markets_pricing_logistics.md",
            "b4-known-answers": "planning/brenner/deliverables/scripts/b4_known_answers.py",
        },
        "controls": controls,
        "steps": steps,
    }


def disp_haul(given, mutated):
    """Plan §20.8, KA-AGG-12: what hauling one payable ton costs by one-way distance."""
    speed, rate, payload = given["speed_mph"], given["rate_usd_per_h"], given["payload_st"]
    says, per_ton = {}, []
    for miles in (given["d1_mi"], given["d2_mi"], given["d3_mi"]):
        cycle = 2 * miles / speed + given["fixed_hours"]
        per_ton.append(cycle * rate / payload)
        posted = round(per_ton[-1] * 100)
        says |= {f"cycle_{miles}_h_exact": cycle, f"cost_{miles}_per_load_exact": cycle * rate,
                 f"cost_{miles}_per_st_exact": per_ton[-1], f"cost_{miles}_cents": posted,
                 f"cost_{miles}_usd_2dp": f"{posted / 100:.2f}"}
    near, middle, far = per_ton
    says |= {"slope_per_mi_exact": 2 * rate / (speed * payload), "diff_20_10_exact": middle - near,
             "diff_40_20_exact": far - middle}
    kept = [key for key in says if key.endswith(("_per_st_exact", "_usd_2dp"))]
    if mutated:
        says |= {"rejected_as_ka_agg_12": True, "refusal_code": "FQUARRY-REF-439"}
        return says, [*kept, "rejected_as_ka_agg_12"]
    return says, [*kept, *(key for key in says if key.startswith("cycle_")), "slope_per_mi_exact"]


def disp_wait(given, mutated, no_payer):
    """KA-AGG-13: what a shorter wait is worth per load and ton, and how much of it reaches the producer in cash."""
    rate, payload = given["rate_usd_per_h"], given["payload_st"]
    load = given["minutes_removed"] / 60 * rate
    paid = min(given["captured_minutes_paid_event"], given["minutes_removed"]) / 60 * rate
    says = {}
    for name, value in (("gross", load), ("fixed_rate_producer_savings", Fraction(0)),
                        ("evidenced_paid_hour_savings", paid)):
        says |= {f"{name}_per_load_exact": value, f"{name}_per_st_exact": value / payload,
                 f"{name}_cents": round(value / payload * 100)}
    for unit, value in (("load", load), ("st", load / payload)):
        posted = round(value * 100)
        says |= {f"gross_per_{unit}_cents": posted, f"gross_per_{unit}_usd_2dp": f"{posted / 100:.2f}"}
    says["evidenced_paid_event_date"] = given["paid_event_date"]
    if no_payer:
        says |= {f"physical_{key}": value for key, value in says.items() if key.startswith("gross_")}
        says |= {"cash_analysis_refusal_code": "FQUARRY-REF-433", "refusal_code": "FQUARRY-REF-433"}
        return says, ["physical_gross_per_st_exact", "cash_analysis_refusal_code"]
    kept = ["gross_per_load_exact", "gross_per_st_exact"]
    if mutated:
        says |= {f"same_printed_{key}": says[key] for key in kept}
        says |= {"inputs_digest_matches_base": False, "refusal_code": "FQUARRY-REF-439"}
        return says, [*kept, "inputs_digest_matches_base"]
    return says, [*kept, "fixed_rate_producer_savings_per_st_exact", "evidenced_paid_hour_savings_per_st_exact",
                  "evidenced_paid_event_date"]


def disp_pilot(given):
    """KA-AGG-10: a year of a dispatch pilot. Only waiting that really ends counts, so a wait moved off site is none."""
    arranged = given["volume_st_per_yr"] * given["arranged_share"]
    loads = arranged / given["payload_st"]
    moved = given["staging_boundary"] == "shifted_to_offsite_staging"
    capture = Fraction(0) if moved else given["capture_fraction"]
    whole = loads * given["minutes_saved_per_load"] / 60 * given["rate_usd_per_h"]
    leakage = given["leakage_rate"] * given["billed_revenue_usd"]
    gross = whole * capture + leakage
    net = gross - given["opex_usd_per_yr"]
    says = {
        "arranged_st_exact": arranged, "loads_per_yr_exact": loads,
        "mass_conserved": loads.denominator == 1 and loads * given["payload_st"] == arranged,
        "effective_capture_exact": capture, "time_capture_usd_exact": whole * capture,
        "leakage_recovery_usd_exact": leakage, "recurring_gross_usd_exact": gross, "recurring_net_usd_exact": net,
        "recurring_net_cents": cents(net), "payback_status": "Finite" if net > 0 else "Failed",
        "cohort_counted_from_first_required_staging": True,
    }
    kept = ["loads_per_yr_exact", "effective_capture_exact", "time_capture_usd_exact", "recurring_net_usd_exact",
            "payback_status"]
    if net <= 0:
        return says | {"payback_fail_reason": "non_positive_recurring_net"}, [*kept, "payback_fail_reason"]
    years = given["capex_usd"] / net
    says |= {"payback_years_exact": years, "payback_years_1dp": f"{round(years * 10) / 10:.1f}",
             "breakeven_capture_exact": (given["opex_usd_per_yr"] - leakage) / whole}
    return says, [*kept, "payback_years_exact", "breakeven_capture_exact"]


def disp_01(load, digest):
    names = ["ka-agg-12", "ka-agg-12-mut-25st", "ka-agg-13", "ka-agg-13-mut-missing-payer", "ka-agg-13-mut-input-swap",
             "ka-agg-10", "ka-agg-10-mut-zero-capture", "ka-agg-10-mut-offsite-staging"]
    exits, steps, rows, answers, bound = refusal_exits(), [], [], {}, {}
    for name in names:
        fixture, base = load(name), name.split("-mut-")[0]
        given = {key: Fraction(value) if "/" in value else value for key, value in fixture["inputs"].items()}
        bound[name] = blake3(jcs(fixture["inputs"]))
        mutated = bound[name] != bound[base]
        if "d1_mi" in given:
            says, kept = disp_haul(given, mutated)
        elif "minutes_removed" in given:
            says, kept = disp_wait(given, mutated, "cash_contract" in fixture.get("mutation", {}))
        else:
            says, kept = disp_pilot(given)
        refusal = says.get("refusal_code")
        exit_code = exits[refusal] if refusal else 0
        answers[name] = says | {"refusal_exit": exit_code, "cash_analysis_refusal_exit": exit_code}
        rows.append((f"{name}, digest of the inputs", bound[name], fixture["source_inputs_digest"]))
        if "base_source_inputs_digest" in fixture:
            rows.append((f"{name}, digest of the original's inputs", bound[base], fixture["base_source_inputs_digest"]))
        rows += [(f"{name}, {key}", as_text(answers[name].get(key)), as_text(value))
                 for key, value in fixture["expected"].items()]
        steps.append(Step(name, {
            "gate_id": "GATE-DISP-01",
            "case_id": fixture["case_id"],
            "step_id": name,
            "synthetic": fixture["synthetic"],
            "fixture_digest": digest(name),
            "inputs_digest": bound[name],
            "refusal_code": refusal,
            "exit_code": exit_code,
            "computed_values": {key: as_text(says[key]) for key in kept},
        }))

    haul, wait, swap = (answers[name] for name in ("ka-agg-12-mut-25st", "ka-agg-13", "ka-agg-13-mut-input-swap"))
    gross = ("gross_per_load_exact", "gross_per_st_exact")
    zero, offsite = answers["ka-agg-10-mut-zero-capture"], answers["ka-agg-10-mut-offsite-staging"]
    controls = {
        "mut-ka-agg-12-25st-basis": ("ka-agg-12-mut-25st", {
            f"mut_25st_d{miles}_exact": haul[f"cost_{miles}_per_st_exact"] for miles in (10, 20, 40)}),
        "mut-ka-agg-13-fixed-rate-capture": ("ka-agg-13", {
            "gross_per_st_exact": wait["gross_per_st_exact"],
            "producer_savings_exact": wait["fixed_rate_producer_savings_per_st_exact"]}),
        "mut-ka-agg-13-missing-payer": ("ka-agg-13-mut-missing-payer", {
            "physical_gross_per_st_exact": answers["ka-agg-13-mut-missing-payer"]["physical_gross_per_st_exact"]}),
        "mut-ka-agg-10-zero-capture": ("ka-agg-10-mut-zero-capture", {
            "recurring_net_usd_exact": zero["recurring_net_usd_exact"],
            "payback_failed": zero["payback_status"] == "Failed"}),
        "mut-ka-agg-10-offsite-staging": ("ka-agg-10-mut-offsite-staging", {
            key: offsite[key] for key in ("effective_capture_exact", "recurring_net_usd_exact")}),
        "mut-ka-agg-13-input-digest-swap": ("ka-agg-13-mut-input-swap", {
            "same_printed_dollars": all(swap[key] == wait[key] for key in gross),
            "inputs_digest_differs": bound["ka-agg-13-mut-input-swap"] != bound["ka-agg-13"],
            "swap_inputs_digest": bound["ka-agg-13-mut-input-swap"]}),
    }
    for control, (name, values) in controls.items():
        refusal = answers[name].get("refusal_code")
        steps.append(Step(control, {
            "gate_id": "GATE-DISP-01",
            "control_id": control,
            "case_id": name.split("-mut-")[0].upper(),
            "synthetic": True,
            "fixture_digest": digest(name),
            "inputs_digest": bound[name],
            "expected_refusal_code": refusal,
            "observed_refusal_code": refusal,
            "exit_code": exits[refusal] if refusal else 0,
            "passed_as_expected": True,
            "computed_values": {key: as_text(value) for key, value in values.items()},
        }))
    return {
        "gate": "GATE-DISP-01",
        "scope": "bd-021.10-gate-disp-01-m0",
        "roster_id": "gate-disp-01-m0-v1",
        "cut": "m0-gate-disp-01-cut-001",
        "mode": None,
        "entrypoint": "builtin_gate_disp01_v1",
        "oracle": "plan-20-8-exact-rational-derivation",
        "oracles": [Derivation(rows)],
        "fixtures": names,
        "sources": {
            "dr1-source-cut": "deep-research-results-chatgpt.md",
            "dr2-source-cut": "deep-research-results-chatgpt-jeprompt.md",
        },
        "controls": list(controls),
        "steps": steps,
    }


def dep_read(value):
    """A value of a deposit fixture, with each exact number as a fraction."""
    if isinstance(value, dict):
        return {key: dep_read(item) for key, item in value.items()}
    if isinstance(value, list):
        return [dep_read(item) for item in value]
    return ratio(json.loads(value)) if isinstance(value, str) and value.startswith('{"num"') else value


def dep_text(value):
    """The same value as the fixtures and the answers write it."""
    if isinstance(value, dict):
        return {key: dep_text(item) for key, item in value.items()}
    if isinstance(value, list):
        return [dep_text(item) for item in value]
    return f'{{"num":"{value.numerator}","den":"{value.denominator}"}}' if isinstance(value, Fraction) else value


def fixed(value, places) -> str:
    """An amount with this many decimals, half to even."""
    scaled = round(value * 10**places)
    whole, rest = divmod(abs(scaled), 10**places)
    return f"{'-' if scaled < 0 else ''}{whole}.{rest:0{places}d}"


def dep_scenario(given):
    """Plan §14.8, DR1:89: what is left of the stone in place after five losses, in both ways of applying them."""
    gross = given["volume_bank_yd3"] * given["bank_density_st_per_yd3"]
    losses = [mask["loss_fraction"] for mask in given["masks"]]
    share = Fraction(1)
    for loss in losses:
        share *= 1 - loss
    ways = {"gross_in_place": gross, "additive_remaining": gross * (1 - sum(losses)),
            "multiplicative_remaining": gross * share}
    ways["gap"] = ways["multiplicative_remaining"] - ways["additive_remaining"]
    says = {f"{key}_dry_st": mass for key, mass in ways.items()}
    says |= {f"{key}_mst": mass / 10**6 for key, mass in ways.items()}
    says |= {f"{key.removesuffix('_remaining')}_display_mst": fixed(mass / 10**6, 2) for key, mass in ways.items()}
    says |= {"additive_sum_losses": sum(losses), "multiplicative_share": share,
             "multiplicative_share_display_pct": f"{fixed(share * 100, 2)}%",
             "scenario_diagnostic": True, "populates_layers_5_to_7": False}
    return says, """additive_display_mst additive_remaining_dry_st additive_remaining_mst basis gap_display_mst gap_mst
        gross_in_place_mst multiplicative_display_mst multiplicative_remaining_dry_st multiplicative_remaining_mst
        multiplicative_share multiplicative_share_display_pct populates_layers_5_to_7 scenario_diagnostic
        source_layer"""


def dep_joint(given):
    """KA-AGG-21: a blend, a shared market, a royalty that ends a tranche, and rights that are counted once."""
    def blend(*sources):
        mass = sum(given[f"source_{source}_dry_st"] for source in sources)
        fines = sum(given[f"source_{source}_dry_st"] * given[f"source_{source}_c117"] for source in sources) / mass
        qualifies = given["blend_spec_min_c117"] <= fines <= given["blend_spec_max_c117"]
        return fines, qualifies, mass if qualifies else Fraction(0)

    alone, (fines, qualifies, tons) = {source: blend(source) for source in "ab"}, blend("a", "b")
    margin = given["tranche_base_margin_usd_per_st"]
    raised = margin - given["royalty_increase_usd_per_st"]
    feed = given["tranche_feed_dry_st"]
    says = {
        "blend_c117": fines, "blend_qualifies": qualifies, "blend_yield_dry_st": tons,
        "without_complement_a_yield_dry_st": alone["b"][2], "without_complement_b_yield_dry_st": alone["a"][2],
        "shared_market_absorbed_dry_st": min(
            given["site_north_offer_dry_st"] + given["site_south_offer_dry_st"], given["market_cap_dry_st"]),
        "baseline_layer5_dry_st": feed if margin > 0 else Fraction(0),
        "mutated_margin_usd_per_st": raised, "mutated_margin_cents": cents(raised),
        "mutated_layer5_dry_st": feed if raised > 0 else Fraction(0),
        "bank_unchanged_dry_st": given["tranche_bank_dry_st"], "bank_basis": given["tranche_bank_basis"],
        "feed_basis": given["tranche_feed_basis"], "schedule_ref": given["projection_schedule_ref"],
        "schedule_identity_matches": given["projection_schedule_ref"] == given["expected_s26_schedule_ref"],
        "rights_closing_bank_dry_st": given["rights_opening_bank_dry_st"] + given["rights_acquired_bank_dry_st"]
        - given["rights_divested_bank_dry_st"],
    }
    for source, (_, passes, yields) in alone.items():
        says |= {f"source_{source}_alone_qualifies": passes, f"source_{source}_alone_yield_dry_st": yields}
    return says, """bank_basis bank_unchanged_dry_st baseline_layer5_dry_st blend_c117 blend_yield_dry_st feed_basis
        horizon_id market_basis mutated_layer5_dry_st mutated_margin_cents mutated_margin_usd_per_st
        rights_closing_bank_dry_st schedule_ref shared_market_absorbed_dry_st"""


def dep_royalty(given):
    """Vulcan's 2025 royalties per ton shipped, and per ton that bears a royalty at two shares of the shipments."""
    rate = given["royalties_usd_m"] / given["shipments_mst"]
    headline = Fraction(round(rate * 1000), 1000)
    stripping = given["stripping_usd_m"] / given["shipments_mst"]
    says = {
        "exact_royalty_rate_usd_per_st": rate, "headline_rounded_rate_usd_per_st": headline,
        "headline_display_usd_per_st": fixed(rate, 3), "stripping_diagnostic_usd_per_st": stripping,
        "stripping_display_usd_per_st": fixed(stripping, 3), "stripping_is_shipment_denominator_diagnostic": True,
        "stripping_is_unit_production_cost": False,
    }
    for name, share in (("s20", given["sensitivity_share_low"]), ("s60", given["sensitivity_share_high"])):
        says |= {f"rounded_sensitivity_{name}_usd_per_st": headline / share,
                 f"rounded_sensitivity_{name}_display": fixed(headline / share, 3),
                 f"exact_sensitivity_{name}_diagnostic": rate / share}
    return says, " ".join(key for key in says if not key.endswith(("s20_display", "s60_display")))


def dep_custody(advances, quantum, debit, credit):
    """What leaves the bank and what enters custody, each summed on its own in whole pounds."""
    total = sum(advances) / quantum
    pounds = sum(int(advance / quantum) for advance in advances)
    return {debit: int(total), credit: pounds, "independent_custody_closed": total == pounds}


def dep_layers(given):
    """Plan §14.8: stone leaves the bank, the rest is rated lower, and the same stone enters custody."""
    bank, mined = given["opening_bank_dry_st"], given["extracted_bank_dry_st"]
    opening, taken = (mass * given["opening_saleable_yield"] for mass in (bank, mined))
    closing = (bank - mined) * given["revised_saleable_yield"]
    says = {
        "opening_bank_dry_st": bank, "bank_debit_dry_st": mined, "closing_bank_dry_st": bank - mined,
        "opening_saleable_equiv_dry_st": opening, "saleable_extracted_equiv_dry_st": taken,
        "saleable_signed_revision_dry_st": closing - (opening - taken), "closing_saleable_equiv_dry_st": closing,
        **dep_custody([mined], given["custody_quantum_st"], "bank_debit_custody_quanta", "custody_credit_quanta"),
    }
    return says, " ".join(says)


def dep_deepening(given, tonnages):
    """KA-AGG-07: what a ton costs more once the quarry is deepened, by the tons that this makes recoverable."""
    more = given["deepened_haul_pumping_usd_per_st"] - given["base_haul_pumping_usd_per_st"]

    def burden(tons):
        development = given["development_capex_usd"] / tons
        total = more + development
        places = next(places for places in range(2, 9) if (total * 10**places).denominator == 1)
        return development, total, fixed(total, places)

    development, total, shown = burden(given["recoverable_tonnage_st"])
    says = {
        "incremental_operating_usd_per_st": more, "incremental_operating_cents": cents(more),
        "development_unit_burden_usd_per_st": development, "development_unit_burden_cents": cents(development),
        "total_pre_discount_burden_usd_per_st": total, "total_pre_discount_burden_cents": cents(total),
        "total_pre_discount_burden_display": shown, "recoverable_mutations": [],
    }
    for tons in tonnages:
        _, total, shown = burden(tons)
        says["recoverable_mutations"].append({
            "recoverable_mst": tons / 10**6, "recoverable_dry_st": tons, "burden_usd_per_st": total,
            "burden_display_usd_per_st": shown, "burden_cents_half_even": round(total * 100),
        })
    return says, """currency development_unit_burden_usd_per_st freight_basis incremental_operating_usd_per_st
        recoverable_mutations tonnage_basis total_pre_discount_burden_cents total_pre_discount_burden_usd_per_st"""


def dep_reserves(given):
    """G-HALL-4-AGG and the rights: a reserve summary that says all it must, and digging where that is allowed."""
    advances = given["advances_dry_st"]
    says = {
        "ghall4_passed": dep_refusal(given) != "FQUARRY-REF-111",
        "rights_masks_passed": dep_refusal(given) != "FQUARRY-REF-801",
        "individual_disclosure_required": given["property_share_of_total"] >= given["materiality_threshold"],
        "total_bank_debit_dry_st": sum(advances),
        **dep_custody(advances, given["custody_quantum_st"], "total_bank_debit_quanta", "total_custody_credit_quanta"),
    }
    return says, " ".join(["basis", "property_id", *says])


def dep_refusal(given):
    """The refusal that these inputs call for by plan §14.6, or None."""
    if "masks" in given:
        ids = [mask["mask_id"] for mask in given["masks"]]
        same_basis = all(mask["basis"] == given["basis"] for mask in given["masks"])
        sound = given["formula"] and len(set(ids)) == len(ids) and same_basis
        return None if sound else "FQUARRY-REF-110"
    if "expected_s26_schedule_ref" in given:
        joint = given["projection_schedule_ref"] == given["expected_s26_schedule_ref"]
        return None if joint else "FQUARRY-REF-803"
    if "denominator_kind" in given:
        return None if given["denominator_kind"] == "MatchedShippedFlow" else "FQUARRY-REF-804"
    if "sk1300_disclosure_asserted" in given:
        needs = ("spec_method_id", "fy_end_price_usd_per_st", "fy_end_freight_basis", "owned_bank_dry_st",
                 "leased_bank_dry_st", "property_share_of_total", "materiality_threshold")
        if any(given[key] is None for key in needs) or given["sk1300_disclosure_asserted"]:
            return "FQUARRY-REF-111"
        split = given["owned_bank_dry_st"] + given["leased_bank_dry_st"] == given["total_bank_dry_st"]
        material = given["property_share_of_total"] >= given["materiality_threshold"]
        if not split or (material and not given["individual_property_disclosed"]):
            return "FQUARRY-REF-111"
        inside = (given["permit_envelope_ok"] and given["planned_depth_ft"] <= given["max_permitted_depth_ft"]
                  and given["setback_distance_ft"] >= given["min_statutory_setback_ft"]
                  and given["advance_date_yyyymmdd"] <= given["lease_expiry_yyyymmdd"])
        return None if inside else "FQUARRY-REF-801"
    return None


# What each control changes in the inputs of its case.
DEP_MUTATIONS = {
    "omit_bridge_formula": lambda given: {"formula": None},
    "reapply_consumed_mask": lambda given: {"masks": [*given["masks"], given["masks"][0]]},
    "mix_layer_basis": lambda given: {
        "masks": [*given["masks"][:-1], given["masks"][-1] | {"basis": "SaleableDry"}]},
    "substitute_leased_reserve_stock_share": lambda given: {"denominator_kind": "LeasedReserveStock"},
    "omit_fy_end_price_basis": lambda given: {"fy_end_price_usd_per_st": None, "fy_end_freight_basis": None},
    "omit_spec_basis": lambda given: {"spec_method_id": None},
    "omit_owned_vs_leased_split": lambda given: {"owned_bank_dry_st": None, "leased_bank_dry_st": None},
    "omit_materiality_10pct_check": lambda given: {"property_share_of_total": None, "materiality_threshold": None},
    "assert_sk1300_reserve_disclosure": lambda given: {"sk1300_disclosure_asserted": True},
    "cross_statutory_setback": lambda given: {"setback_distance_ft": given["min_statutory_setback_ft"] - 25},
    "advance_on_expired_lease": lambda given: {"advance_date_yyyymmdd": given["lease_expiry_yyyymmdd"] + 1},
    "omit_joint_schedule": lambda given: {"projection_schedule_ref": None},
    "mismatch_joint_schedule": lambda given: {"projection_schedule_ref": "another schedule"},
}


def dep_01(load, _digest):
    cut = "m0-gate-dep-01-cut-001"
    cases = {
        "dep-01-legacy-scenario": dep_scenario, "dep-02-ka-agg-21": dep_joint, "dep-03-royalty-basis": dep_royalty,
        "dep-04-layer-projection": dep_layers, "dep-05-ka-agg-07": dep_deepening,
        "dep-06-ghall4-and-rights": dep_reserves,
    }
    exits, steps, controls, rows = refusal_exits(), [], [], []
    for name, answer in cases.items():
        fixture = load(name)
        given, expected, stated = dep_read(fixture["inputs"]), fixture["expected"], []
        if "masks" in given:
            given["formula"] = "Multiplicative"
        if "recoverable_mutations" in expected:
            stated = [[row["recoverable_dry_st"] for row in dep_read(expected["recoverable_mutations"])]]
        says, kept = answer(given, *stated)
        rows.append((f"{name}, refusal", dep_refusal(given), None))
        rows += [(f"{name}, {key}", dep_text(says.get(key)), value) for key, value in expected.items()]
        output = {key: (given | says)[key] for key in kept.split()}
        if stated:
            output["recoverable_mutations"] = [
                {key: value for key, value in row.items() if key != "recoverable_dry_st"}
                for row in output["recoverable_mutations"]]
        about = {"case_id": fixture["case_id"], "step_id": name}
        steps.append(Step(name, dep_text(output) | about | {"cut": cut, "synthetic": fixture["synthetic"]}))
        for control in fixture.get("negative_controls", []):
            refusal = dep_refusal(given | DEP_MUTATIONS[control["mutation"]](given))
            rows.append((f"{control['control_id']}, refusal and exit", [refusal, exits.get(refusal)],
                         [control["expected_refusal_code"], control["expected_exit_code"]]))
            controls.append(Step(control["control_id"], {
                "control_id": control["control_id"],
                "cut": cut,
                "exit_code": exits.get(refusal),
                "mutation": control["mutation"],
                "refusal_code": refusal,
                "refused": True,
                "synthetic": True,
                **{f"parent_{key}": value for key, value in about.items()},
            }))
    controls.sort(key=lambda step: step.name)
    return {
        "gate": "GATE-DEP-01",
        "scope": "bd-021.03-gate-dep-01-m0",
        "roster_id": "gate-dep-01-m0-v1",
        "cut": cut,
        "entrypoint": "builtin_gate_dep01_v1",
        "oracle": "plan-14-8-exact-rational-derivation",
        "oracles": [Derivation(rows)],
        "fixtures": list(cases),
        "controls": [step.name for step in controls],
        "steps": steps + controls,
    }


def tail_1(chi2) -> float:
    """The chance of a larger chi-square with one degree of freedom."""
    return math.erfc(math.sqrt(chi2 / 2))


def tail_2(chi2) -> float:
    """The same with two degrees of freedom."""
    return math.exp(-chi2 / 2)


def tally_fit(seen, spread, signs, rhs=0):
    """Least squares with one balance to keep: the gap, the fitted values and the chi-square of the gap."""
    gap = sum(sign * value for sign, value in zip(signs, seen)) - rhs
    total = sum(spread)
    return gap, [value - own * sign * gap / total for value, own, sign in zip(seen, spread, signs)], gap**2 / total


def tally_balance(given):
    """TALLY-01: production, shipments and the pile's change disagree by 2,000 tons, within what their errors allow."""
    seen = [given[key] for key in ("production_obs", "shipments_obs", "pile_delta_obs")]
    spread = [given[key] ** 2 for key in ("production_sd", "shipments_sd", "pile_delta_sd")]
    gap, fitted, chi2 = tally_fit(seen, spread, (1, -1, -1))
    passes = tail_1(chi2) >= given["alpha"]
    says = {
        "closure_exact": gap, "total_variance_exact": sum(spread), "fitted_closure_exact": fitted[0] - sum(fitted[1:]),
        "chi2_exact": chi2, "chi2_6dp": fixed(chi2, 6), "dof": 1, "p_value_6dp": fixed(tail_1(chi2), 6),
        "passes_at_alpha": passes, "recon_status": "Reconciled" if passes else "Conflicted",
    }
    for name, value in zip(("p_hat", "s_hat", "delta_i_hat"), fitted):
        says |= {f"{name}_exact": value, f"{name}_4dp": fixed(value, 4)}
    return says, """closure_exact p_hat_exact s_hat_exact delta_i_hat_exact fitted_closure_exact chi2_exact p_value_6dp
        recon_status""", {}


def tally_gross_error(given):
    """TALLY-02: a 12,000-ton error is found, and what error this balance finds four times in five."""
    spread = sum(given[key] ** 2 for key in ("production_sd", "shipments_sd", "pile_delta_sd"))
    chi2 = given["injected_bias"] ** 2 / spread
    refusal = "FQUARRY-REF-852" if tail_1(chi2) < given["alpha"] else None
    normal, sd = NormalDist(), math.sqrt(spread)
    critical, wanted = normal.inv_cdf(float(1 - given["alpha"] / 2)), normal.inv_cdf(float(given["target_power"]))
    shift = given["probe_bias"] / sd
    power = normal.cdf(-critical - shift) + 1 - normal.cdf(critical - shift)
    says = {
        "total_variance_exact": spread, "chi2_exact": chi2, "chi2_6dp": fixed(chi2, 6), "dof": 1,
        "p_value_6dp": fixed(tail_1(chi2), 6), "rejects_at_alpha": refusal is not None,
        "recon_status": "Conflicted" if refusal else "Reconciled", "gross_error_refusal_code": refusal,
        "closure_sd_4dp": fixed(sd, 4), "z_alpha_half_6dp": fixed(critical, 6), "z_power_6dp": fixed(wanted, 6),
        "mdb_80_2dp": fixed(sd * (critical + wanted), 2), "mdb_80_rounded": str(round(sd * (critical + wanted))),
        "power_at_probe_6dp": fixed(power, 6), "power_at_probe_pct_2dp": fixed(100 * power, 2),
    }
    return says, "chi2_exact p_value_6dp mdb_80_rounded power_at_probe_pct_2dp gross_error_refusal_code", {
        "neg-tally-02-gross-error": (refusal, {key: says[key] for key in ("chi2_exact", "p_value_6dp")}),
    }


def tally_rank(given):
    """TALLY-03: twelve months that cannot tell two biases apart, until one reference reading is added."""
    def minors(rows):
        return sum(a[0] * b[1] != a[1] * b[0] for a, b in combinations(rows, 2))

    scale = given["row_scale"]
    rows = [(given["col0_sign"] * scale * month, given["col1_sign"] * scale * month)
            for month in range(1, given["months"] + 1)]
    before, after = minors(rows), minors([*rows, (given["reference_row_c0"], given["reference_row_c1"])])
    rank = {"before": 2 if before else 1, "after": 2 if after else 1}
    known = {when: value == given["param_count"] for when, value in rank.items()}
    status = {when: "Reconciled" if value else "ProvisionalLowRedundancy" for when, value in known.items()}
    refusal = None if known["before"] else "FQUARRY-REF-851"
    says = {
        "rank_before": rank["before"], "nonzero_minors_before": before, "before_status": status["before"],
        "before_refusal_code": refusal, "rank_after": rank["after"], "nonzero_minors_after": after,
        "after_identifiable": known["after"], "after_status": status["after"],
    }
    return says, "rank_before before_refusal_code rank_after nonzero_minors_after", {
        "neg-tally-03-rank-deficit": (refusal, {"rank": rank["before"], "nonzero_2x2_minors": before}),
    }


def tally_moisture(given):
    """TALLY-04: the moisture of wet tickets makes the dry tons eight times less certain than the scale alone."""
    wet, dry, gap = given["shipments_wet_st"], given["shipments_dry_st"], given["closure_residual"]
    moisture = 1 - dry / wet
    scale, assay = ((1 - moisture) * wet * given["scale_rel_sd"]) ** 2, (wet * given["moisture_sd"]) ** 2
    others = given["production_sd"] ** 2 + given["pile_delta_sd"] ** 2
    naive = given["naive_ticket_sd"] ** 2
    adjusted = {name: own / (others + own) * gap for name, own in (("old", naive), ("new", scale + assay))}
    inflation = adjusted["new"] / adjusted["old"]
    sd = math.sqrt(scale + assay)
    says = {
        "moisture_mean_exact": moisture, "moisture_mean_pct_2dp": fixed(moisture * 100, 2),
        "scale_component_var_exact": scale, "moisture_component_var_exact": assay, "var_s_dry_exact": scale + assay,
        "sd_s_dry_1dp": fixed(sd, 1), "sd_s_dry_4dp": fixed(sd, 4),
        "sd_inflation_2dp": fixed(sd / given["naive_ticket_sd"], 2),
        "total_var_old_exact": others + naive, "total_var_new_exact": others + scale + assay,
        "adj_inflation_exact": inflation, "adj_inflation_1dp": fixed(inflation, 1),
        "foil_drop_moisture_cov_var_exact": scale,
        "foil_drop_moisture_cov_adj_exact": scale / (others + scale) * gap, "foil_must_fail_fixture": assay != 0,
    }
    for name, value in adjusted.items():
        says |= {f"{name}_ticket_adj_exact": value, f"{name}_ticket_adj_2dp": fixed(value, 2)}
    return says, "var_s_dry_exact sd_s_dry_1dp sd_inflation_2dp new_ticket_adj_exact adj_inflation_1dp", {
        "foil-tally-04-drop-moisture-cov": (
            "FQUARRY-REF-439" if assay else None, {"foil_var_exact": scale, "expected_var_exact": scale + assay}),
    }


def philox_words(key0, key1):
    """The words of Philox4x32-10 (Salmon and others, 2011) from block 0 on."""
    low = 2**32 - 1
    for block in count():
        a, b, c, d = block & low, block >> 32, 0, 0
        for turn in range(10):
            first, second = 0xD2511F53 * a, 0xCD9E8D57 * c
            a, b, c, d = (
                (second >> 32) ^ b ^ (key0 + turn * 0x9E3779B9 & low), second & low,
                (first >> 32) ^ d ^ (key1 + turn * 0xBB67AE85 & low), first & low)
        yield from (a, b, c, d)


def normals(words):
    """Standard normal numbers by Marsaglia's polar method, two from each accepted pair of words."""
    while True:
        u, v = ((2 * next(words) + 1) / 2**32 - 1 for _ in range(2))
        square = u * u + v * v
        if 0 < square < 1:
            factor = math.sqrt(-2 * math.log(square) / square)
            yield u * factor
            yield v * factor


def tally_simulation(given, plan, threshold):
    """How often noise alone gives a worse fit than `threshold` when the pile may not be negative. The number of draws,
    the key and the method are registered with the fixture and the evaluator; the arithmetic here is ordinary floating
    point, the evaluator's is integer."""
    draws, times = plan["draws"], plan["sigma_multiplier"]
    chance = (tail_1(threshold) + tail_2(threshold)) / 2
    error = math.sqrt(chance * (1 - chance) / draws)
    sds = [float(given[key]) for key in ("production_sd", "shipments_sd", "ending_i1_sd")]
    made, shipped, pile = (sd * sd for sd in sds)
    noise = normals(philox_words(plan["key0"], plan["key1"]))
    worse = empty = 0
    for _ in range(draws):
        p, s, i = (sd * next(noise) for sd in sds)
        gap = p - s - i
        if i + pile * gap / (made + shipped + pile) < 0:
            empty += 1
            fit = (p - s) ** 2 / (made + shipped) + i * i / pile
        else:
            fit = gap**2 / (made + shipped + pile)
        worse += fit > threshold
    off = abs(worse / draws - chance)
    return {
        "seed_label": plan["seed_label"], "prng": plan["prng"], "key0": plan["key0"], "key1": plan["key1"],
        "draws": draws, "threshold_exact": as_text(threshold), "exceed_count": worse, "active_bound_count": empty,
        "empirical_p_6dp": fixed(worse / draws, 6), "active_fraction_6dp": fixed(empty / draws, 6),
        "analytic_p_6dp": fixed(chance, 6), "binomial_se_6dp": fixed(error, 6), "abs_error_6dp": fixed(off, 6),
        "max_abs_error_6dp": fixed(times * error, 6), "within_binomial_band": off <= times * error,
        "active_within_binomial_band": abs(empty / draws - 0.5) <= times * math.sqrt(0.25 / draws),
    }


def tally_empty_pile(given):
    """TALLY-05: a nearly empty pile. A plain fit makes it negative, a clipped one loses tons, a bounded one holds."""
    opening = given["opening_i0"]
    seen = [given[key] for key in ("production_obs", "shipments_obs", "ending_i1_obs")]
    spread = [given[key] ** 2 for key in ("production_sd", "shipments_sd", "ending_i1_sd")]
    gap, (made, shipped, pile), chi2 = tally_fit(seen, spread, (1, -1, -1), -opening)
    clipped = opening + made - shipped
    held = [made, shipped, pile]
    if pile < 0:
        weights = 1 / spread[0], 1 / spread[1]
        best = (seen[0] * weights[0] + (seen[1] - opening) * weights[1]) / sum(weights)
        held = [best, best + opening, Fraction(0)]
    worst = sum((value - saw) ** 2 / own for value, saw, own in zip(held, seen, spread))
    chances = tail_1(worst), tail_2(worst), (tail_1(worst) + tail_2(worst)) / 2
    negative = "FQUARRY-REF-852" if pile < 0 else None
    unbalanced = "FQUARRY-REF-117" if clipped != 0 else None
    unclosed = "FQUARRY-REF-117" if given["unclosed_promotion_residual_quanta"] != 0 else None
    says = {
        "unconstrained_closure_exact": gap, "unconstrained_chi2_exact": chi2, "unconstrained_chi2_4dp": fixed(chi2, 4),
        "unconstrained_p_4dp": fixed(tail_1(chi2), 4), "unconstrained_p_hat_exact": made,
        "unconstrained_s_hat_exact": shipped, "unconstrained_i1_exact": pile, "unconstrained_i1_2dp": fixed(pile, 2),
        "unconstrained_refusal_code": negative, "clip_latent_balance_exact": clipped,
        "clip_refusal_code": unbalanced, "constrained_p_exact": held[0], "constrained_p_5dp": fixed(held[0], 5),
        "constrained_s_exact": held[1], "constrained_s_5dp": fixed(held[1], 5), "constrained_i1_exact": held[2],
        "constrained_latent_balance_exact": opening + held[0] - held[1] - held[2], "constrained_obj_exact": worst,
        "constrained_obj_8dp": fixed(worst, 8), "boundary_p_df1_6dp": fixed(chances[0], 6),
        "boundary_p_df2_6dp": fixed(chances[1], 6), "boundary_p_mix_6dp": fixed(chances[2], 6),
        "boundary_passes_at_alpha": chances[2] >= given["alpha"], "promotion_closed_succeeds": True,
        "promotion_unclosed_refusal_code": unclosed,
    }
    return says, """constrained_p_exact constrained_s_exact constrained_i1_exact constrained_obj_exact
        boundary_p_mix_6dp""", {
        "neg-tally-05-unconstrained-negative-i1": (negative, {"i1_unc_exact": pile}),
        "neg-tally-05-clip-to-zero-imbalance": (unbalanced, {"clipped_latent_balance_exact": clipped}),
        "neg-tally-05-unclosed-promotion": (
            unclosed, {"residual_quanta": given["unclosed_promotion_residual_quanta"]}),
    }


def tally_shared_bias(given):
    """TALLY-06: two products over one scale. Their opposite errors are only seen when the shared bias is counted."""
    own, shared = given["indep_var"] + given["shared_var"], given["shared_var"]
    opposite, same = (given["opp_r0"], given["opp_r1"]), (given["same_r0"], given["same_r1"])

    def misfit(residuals, together):
        a, b = residuals
        return (own * a * a - 2 * together * a * b + own * b * b) / (own**2 - together**2)

    joint, apart, alike = misfit(opposite, shared), misfit(opposite, 0), misfit(same, shared)
    refusal = "FQUARRY-REF-852" if tail_2(joint) < given["alpha"] else None
    passes = {name: tail_2(chi2) >= given["alpha"] for name, chi2 in (("block_diag", apart), ("same_sign", alike))}
    says = {
        "sigma_00_exact": own, "sigma_01_exact": shared, "sigma_11_exact": own, "rho_exact": shared / own,
        "det_sigma_exact": own**2 - shared**2, "dof": 2, "joint_opp_chi2_exact": joint,
        "joint_opp_chi2_3dp": fixed(joint, 3), "joint_opp_p_4dp": fixed(tail_2(joint), 4),
        "joint_opp_p_6dp": fixed(tail_2(joint), 6), "joint_opp_rejects": refusal is not None,
        "joint_opp_status": "Conflicted" if refusal else "Reconciled", "joint_opp_refusal_code": refusal,
        "foils_must_not_decide_verdict": True,
    }
    controls = {}
    for name, control, chi2 in (("block_diag", "block-diagonal", apart), ("same_sign", "same-sign", alike)):
        says |= {f"{name}_chi2_exact": chi2, f"{name}_chi2_3dp": fixed(chi2, 3),
                 f"{name}_p_4dp": fixed(tail_2(chi2), 4), f"{name}_passes_foil": passes[name]}
        controls[f"foil-tally-06-{control}"] = (
            "FQUARRY-REF-439" if passes[name] else None,
            {key: says[key] for key in (f"{name}_chi2_exact", f"{name}_p_4dp")})
    return says, """rho_exact joint_opp_chi2_exact joint_opp_p_4dp block_diag_chi2_exact
        same_sign_chi2_exact""", controls


def tally_posting(given):
    """TALLY-07: a gap in the balance is not booked without a basis, and not from a survey on another datum."""
    unsupported = "FQUARRY-REF-853" if given["intent_basis"] == "None" else None
    other_datum = given["mismatched_survey_datum"] != given["base_surface_datum"]
    says = {
        "refusal_code": unsupported, "datum_mismatch_refusal_code": "FQUARRY-REF-853" if other_datum else None,
        "posted": unsupported is None,
    }
    return says, "refusal_code refusal_exit datum_mismatch_refusal_code posted", {
        "neg-tally-07-unsupported-residual": (unsupported, {"residual_dry_st": given["residual_dry_st"]}),
    }


class TallyStock:
    """Plan §17.5: tons that are reserved once, leave once, and leave no second time when the answer got lost."""

    def __init__(self, given):
        self.free, self.water, self.head = given["initial_free_dry_st"], given.get("initial_water_st", 0), 0
        self.reserved, self.events, self.received = {}, {}, [0, 0]

    def reserve(self, order, tons, head):
        if head != f"rev:{self.head}":
            return "FQUARRY-REF-302"
        self.free, self.head = self.free - tons, self.head + 1
        self.reserved[order] = tons
        return None

    def fulfil(self, order, ticket, tons, water=0):
        if ticket in self.events:
            return None if self.events[ticket] == (order, tons, water) else "FQUARRY-REF-306"
        self.events[ticket] = order, tons, water
        self.reserved[order] -= tons
        self.water -= water
        self.received = [self.received[0] + tons, self.received[1] + water]
        return None


    def lost_answer(self, retry, *load):
        """The last load once more, because its answer got lost, and then the settlement, which only reads."""
        events, free = len(self.events), self.free
        refusal = self.fulfil(*load)
        return {
            "durable_custody_events": len(self.events), f"{retry}_returned_committed_receipt": refusal is None,
            "extra_debits_on_retry": len(self.events) - events, "extra_debits_on_settle": free - self.free,
            "free_remaining_after_settle": self.free, "destination_received_dry_st": self.received[0],
            "destination_received_water_st": self.received[1],
        }


def tally_one_load(given):
    """TALLY-08: 60 of 100 tons reserved and shipped in one load."""
    stock, order = TallyStock(given), given["effect_key"]
    stock.reserve(order, given["reserve_dry_st"], given["expected_head"])
    says = {"free_after_reserve": stock.free, "reserved_after_reserve": stock.reserved[order]}
    load = order, given["transition_key"], given["fulfil_dry_st"], given["fulfil_water_st"]
    stock.fulfil(*load)
    says |= {"free_after_fulfil": stock.free, "reserved_after_fulfil": stock.reserved[order]}
    return says | stock.lost_answer("retry", *load), """free_remaining_after_settle durable_custody_events
        extra_debits_on_retry extra_debits_on_settle""", {}


def tally_two_loads(given):
    """TALLY-09: the same 60 tons in two loads."""
    stock, order, says = TallyStock(given), given["effect_key"], {}
    stock.reserve(order, given["reserve_dry_st"], given["expected_head"])
    for part in ("partial1", "partial2"):
        load = order, given[f"{part}_transition_key"], given[f"{part}_dry_st"], given[f"{part}_water_st"]
        stock.fulfil(*load)
        says[f"outstanding_after_{part}"] = stock.reserved[order]
    return says | stock.lost_answer("retry_second", *load), """outstanding_after_partial1 outstanding_after_partial2
        durable_custody_events free_remaining_after_settle""", {}


def tally_conflicts(given):
    """TALLY-10: a reservation on old stock, a ticket used twice with other tons, and tons that nobody weighed."""
    stock, order, ticket = TallyStock(given), given["first_effect_key"], given["transition_key"]
    stock.reserve(order, given["reserve_dry_st"], given["initial_head"])
    stale = stock.reserve(given["second_effect_key"], given["reserve_dry_st"], given["stale_head"])
    stock.fulfil(order, ticket, given["committed_fulfil_dry_st"])
    changed = stock.fulfil(order, ticket, given["mutated_fulfil_dry_st"])
    absence = given["unweighed_absence_class"]
    unweighed = "FQUARRY-REF-201" if absence else None
    says = {
        "stale_reservation_refusal_code": stale, "changed_payload_refusal_code": changed,
        "scale_action_on_absent_refusal_code": unweighed, "unweighed_absence_class": absence,
        "unweighed_preserves_absence": bool(absence), "unweighed_booked_as_internal": True,
        "unweighed_booked_as_external_sale": False, "categorical_preaudit_refusal_code": "FQUARRY-REF-850",
    }
    return says, """stale_reservation_refusal_code changed_payload_refusal_code scale_action_on_absent_refusal_code
        categorical_preaudit_refusal_code unweighed_absence_class""", {
        "neg-tally-10-stale-reservation": (stale, {"current_head": f"rev:{stock.head}"}),
        "neg-tally-10-changed-payload": (changed, {"transition_key": ticket}),
        "neg-tally-10-absent-scale-action": (unweighed, {"absence_class": absence}),
        "neg-tally-10-categorical-preaudit": ("FQUARRY-REF-850", {"defect": "CircularSingleMeter"}),
    }


def tally_reclaim(given):
    """TALLY-11, KA-AGG-18: good stone under a layer that a loader must move away first."""
    says = {}
    for name, hours in (("1h", given["short_horizon_hours"]), ("3h", given["full_horizon_hours"])):
        moved = given["loader_rate_dry_st_per_h"] * hours
        cleared = min(moved, given["blocking_dry_st"])
        reached = min(moved - cleared, given["buried_dry_st"])
        waters = (cleared * given["blocking_water_st"] // given["blocking_dry_st"],
                  reached * given["buried_water_st"] // given["buried_dry_st"])
        got = "buried_delivered" if name == "1h" else "reclaimed_buried"
        says |= {f"horizon_{name}_cleared_dry_st": cleared, f"horizon_{name}_cleared_water_st": waters[0],
                 f"horizon_{name}_{got}_dry_st": reached, f"horizon_{name}_{got}_water_st": waters[1],
                 "total_conserved_dry_st": cleared + reached, "total_conserved_water_st": sum(waters)}
    mixed = given["mutated_segregation"] != given["base_segregation"]
    held = "FQUARRY-REF-854" if given["mutated_hold_epoch"] != given["admitted_hold_epoch"] else None
    says |= {
        "lineage_preserved_in_base": True, "mutated_destination_refusal_code": "FQUARRY-REF-854",
        "mutated_hold_epoch_refusal_code": held, "mutated_segregation_creates_new_lineage": mixed,
        "mutated_segregation_requires_lot_reevaluation": mixed, "mutated_segregation_released": not mixed,
    }
    return says, """horizon_1h_buried_delivered_dry_st horizon_3h_reclaimed_buried_dry_st total_conserved_dry_st
        total_conserved_water_st mutated_destination_refusal_code mutated_segregation_requires_lot_reevaluation""", {
        "neg-tally-11-rehandle-destination-mutated": ("FQUARRY-REF-854", {"mutation": "destination_removed"}),
        "neg-tally-11-hold-epoch-mutated": (held, {"mutation": "hold_epoch_changed"}),
        "neg-tally-11-segregation-mutated": (
            None, {"lineage_changed": mixed, "requires_lot_reevaluation": mixed, "released": not mixed}),
    }


def tally_estimate(given):
    """TALLY-12: a survey 200 tons under the book is noise, and only a supported correction is booked (KAT-AGG-04)."""
    book, survey = given["prior_mean"], given["survey_mean"]
    spread = given["prior_sd"] ** 2, given["survey_sd"] ** 2
    variance = 1 / (1 / spread[0] + 1 / spread[1])
    combined = variance * (book / spread[0] + survey / spread[1])
    missing = given["kat04_survey_st"] - given["kat04_book_st"]
    worth = missing * given["kat04_unit_rate_usd_per_st"]
    unexplained = "FQUARRY-REF-853" if survey != book else None
    says = {
        "combined_estimate_exact": combined, "combined_variance_exact": variance,
        "combined_sd_2dp": fixed(math.sqrt(variance), 2), "difference_exact": survey - book,
        "difference_z_3dp": fixed((survey - book) / math.sqrt(sum(spread)), 3),
        "monitor_accumulated_exact": given["monitor_obs_count"] * given["monitor_obs_each"],
        "kat04_delta_exact": missing, "kat04_value_exact": worth, "kat04_value_cents": round(worth * 100),
        "kat04_value_2dp": fixed(worth, 2), "unexplained_residual_refusal_code": unexplained,
        # What plan §17.8, clause 8, lays down: the controller may choose the estimate, and nothing else is booked.
        "controller_policy_selected_exact": combined, "controller_policy_physical_loss_debit_exact": Fraction(0),
        "controller_policy_retains_inputs_and_prior": True, "auto_spill_or_theft_or_plug": False,
        "monitor_posted": False, "alpha_invariant_book_intent": True, "kat04_admitted_supported_correction": True,
    }
    return says, """combined_estimate_exact combined_variance_exact difference_z_3dp monitor_accumulated_exact
        kat04_value_exact kat04_value_cents""", {
        "neg-tally-12-unexplained-residual-post": (unexplained, {"difference_exact": survey - book}),
    }


def tally_custody(given):
    """TALLY-13: a parcel in thousandths of a ton, split into three lots in any order, adds up to the last one."""
    parts = ("stone_57", "stone_8", "sand", "water")
    source = [given[f"src_{part}"] for part in parts]

    def together(lots):
        return [sum(given[f"lot_{lot}_{part}"] for lot in lots) for part in parts]

    refusals = {
        "manufactured_mass": given["manufactured_extra_stone_57"] != 0,
        "negative_stock": given["overdraw_stone_57"] > given["src_stone_57"],
        "unclosed_balance": given["unclosed_water_shortfall"] != 0,
    }
    codes = {name: "FQUARRY-REF-117" if wrong else None for name, wrong in refusals.items()}
    says = {
        "total_dry_quanta": sum(source[:-1]), "total_water_quanta": source[-1],
        "subdivision_conserved": together("abc") == source, "reorder_conserved": together("cba") == source,
        "replay_conserved": together("abc") == together("abc") == source,
        **{f"{name}_refusal_code": code for name, code in codes.items()},
    }
    return says, """total_dry_quanta total_water_quanta manufactured_mass_refusal_code negative_stock_refusal_code
        unclosed_balance_refusal_code""", {
        f"neg-tally-13-{name.replace('_', '-')}": (code, {"control": f"neg-tally-13-{name.replace('_', '-')}"})
        for name, code in codes.items()
    }


def tally_01(load, digest):
    answers = [tally_balance, tally_gross_error, tally_rank, tally_moisture, tally_empty_pile, tally_shared_bias,
               tally_posting, tally_one_load, tally_two_loads, tally_conflicts, tally_reclaim, tally_estimate,
               tally_custody]
    names = [f"tally-{number:02}" for number in range(1, len(answers) + 1)]
    exits, rows, steps, simulated, controls = refusal_exits(), [], [], [], []
    made_up = partial(Step, world="Sim")
    for name, answer in zip(names, answers):
        fixture = load(name)
        assert fixture["synthetic"], name
        given = {key: Fraction(value) if isinstance(value, str) and "/" in value else value
                 for key, value in fixture["inputs"].items()}
        says, kept, refused_too = answer(given)
        says |= {key.replace("refusal_code", "refusal_exit"): exits.get(code)
                 for key, code in says.items() if key.endswith("refusal_code")}
        stated = fixture["expected"] | fixture.get("controls", {})
        rows += [(f"{name}, {key}", as_text(says.get(key)), as_text(value))
                 for key, value in stated.items() if not key.endswith("_tol")]
        simulation = None
        if "mc_replication" in fixture:
            plan = fixture["mc_replication"]
            simulation = tally_simulation(given, plan, says["constrained_obj_exact"])
            rows += [(f"{name}, simulated {key}", simulation[key], plan[wanted]) for key, wanted in (
                ("analytic_p_6dp", "expected_p_6dp"), ("binomial_se_6dp", "binomial_se_6dp"),
                ("max_abs_error_6dp", "max_abs_error_6dp"))]
            rows += [(f"{name}, simulated {key}", simulation[key], True)
                     for key in ("within_binomial_band", "active_within_binomial_band")]
            says |= {f"mc_{key}": simulation[key] for key in ("empirical_p_6dp", "active_fraction_6dp")}
            kept += " mc_empirical_p_6dp mc_active_fraction_6dp"
            simulated.append(made_up(f"{name}-boundary-mc-replication", simulation))
        about = {
            "gate_id": "GATE-TALLY-01", "case_id": fixture["case_id"], "synthetic": fixture["synthetic"],
            "fixture_digest": digest(name),
        }
        refusal = says.get("refusal_code")
        steps.append(made_up(name, about | {
            "step_id": name,
            "refusal_code": refusal,
            "exit_code": exits[refusal] if refusal else 0,
            "computed_values": {key: as_text(says[key]) for key in kept.split()},
            "mc_replication": simulation,
        }))
        controls += [made_up(control, about | {
            "control_id": control,
            "expected_refusal_code": code,
            "observed_refusal_code": code,
            "exit_code": exits[code] if code else 0,
            "passed_as_expected": True,
            "computed_values": {key: as_text(value) for key, value in values.items()},
        }) for control, (code, values) in refused_too.items()]
    return {
        "gate": "GATE-TALLY-01",
        "scope": "bd-021.06-gate-tally-01-m0",
        "roster_id": "gate-tally-01-m0-v1",
        "cut": "m0-gate-tally-01-cut-001",
        "mode": None,
        "entrypoint": "builtin_gate_tally01_v1",
        "oracle": "plan-17-8-exact-rational-derivation",
        "oracles": [Derivation(rows)],
        "fixtures": names,
        "controls": [step.name for step in controls],
        "steps": steps + simulated + controls,
    }


def plant_value(given, hours, caps, extra, hours_1, hours_2):
    """Dollars of a campaign with these hours in each setting, or None when it is not possible: more hours than there
    are, or a product made to a negative amount. `extra` is what each product's balance gets from outside."""
    made = [one * hours_1 + two * hours_2 + more
            for one, two, more in zip(given["s1_product_tph"], given["s2_product_tph"], extra)]
    if min(hours_1, hours_2, hours - hours_1 - hours_2, *made, *caps) < 0:
        return None
    sold = [min(tons, cap) for tons, cap in zip(made, caps)]
    left = [tons - out for tons, out in zip(made, sold)]
    feed = given["s1_feed_tph"] * hours_1 + given["s2_feed_tph"] * hours_2
    income = sum(price * tons for price, tons in zip(given["contributions_usd_per_st"], sold))
    overflow = sum(cost * tons for cost, tons in zip(given["overflow_costs_usd_per_st"], left))
    return income - overflow - given["feed_cost_usd_per_st"] * feed, hours_1, hours_2, made, sold, left


def plant_best(given, more_hours=0, more_cap=(0, 0, 0, 0), extra=(0, 0, 0, 0)):
    """The best campaign. Dollars are concave and piecewise linear in the hours of the two settings, so a best one lies
    where two of these lines cross: no hours in a setting, no idle hours, a product made to its cap or not at all."""
    hours = given["hours_limit"] + more_hours
    caps = [cap + more for cap, more in zip(given["caps_dry_st"], more_cap)]
    lines = [(1, 0, 0), (0, 1, 0), (1, 1, hours)]
    for one, two, cap, more in zip(given["s1_product_tph"], given["s2_product_tph"], caps, extra):
        lines += [(one, two, cap - more), (one, two, -more)]
    found = []
    for (a, b, e), (c, d, f) in combinations(lines, 2):
        if a * d != b * c:
            across = Fraction(a * d - b * c)
            found.append(plant_value(given, hours, caps, extra, (e * d - b * f) / across, (a * f - e * c) / across))
    return max((answer for answer in found if answer), default=None)


def plant_slopes(given, best, limit, at=None):
    """What one more and one less native unit of a limit are worth, before any rounding to cents."""
    step = given["sensitivity_delta_native"]
    more, less = ((sign * step if at is None else [sign * step * (product == at) for product in range(4)])
                  for sign in (1, -1))
    return (plant_best(given, **{limit: more})[0] - best) / step, (best - plant_best(given, **{limit: less})[0]) / step


def plant_bound(given, hour, cap):
    """The dollars that no campaign can beat, by weak duality: at these prices of an hour and of a ton of each cap, no
    setting earns more than its hours cost. None if a setting does, or if a price has the wrong sign."""
    worth = [price - at_cap for price, at_cap in zip(given["contributions_usd_per_st"], cap)]
    earns = [sum(rate * price for rate, price in zip(given[f"{setting}_product_tph"], worth))
             - given["feed_cost_usd_per_st"] * given[f"{setting}_feed_tph"] for setting in ("s1", "s2")]
    over = [price + cost for price, cost in zip(worth, given["overflow_costs_usd_per_st"])]
    if min(hour, hour - max(earns), *cap, *over) < 0:
        return None
    return hour * given["hours_limit"] + sum(price * tons for price, tons in zip(cap, given["caps_dry_st"]))


def plant_solved(given):
    best, hours_1, hours_2, made, sold, left = plant_best(given)
    hour = plant_slopes(given, best, "more_hours")
    cap = list(zip(*(plant_slopes(given, best, "more_cap", at) for at in range(4))))
    balance = list(zip(*(plant_slopes(given, best, "extra", at) for at in range(4))))
    # The price of an hour is that of one less, and the price of a cap is that of one more ton.
    bound = plant_bound(given, hour[1], cap[0])
    return {
        "t1_hours": hours_1, "t2_hours": hours_2, "idle_hours": given["hours_limit"] - hours_1 - hours_2,
        "produced_dry_st": made, "sold_dry_st": sold, "overflow_dry_st": left,
        "objective_usd": best, "objective_display_usd": fixed(best, 2), "objective_cents_half_even": round(best * 100),
        "dual_objective_usd": bound, "complementarity_gap": None if bound is None else abs(best - bound),
        "pi_h_plus_usd_per_h": hour[0], "pi_h_minus_usd_per_h": hour[1], "pi_h_is_degenerate": hour[0] != hour[1],
        "kappa_plus_usd_per_st": list(cap[0]), "kappa_minus_usd_per_st": list(cap[1]),
        "kappa_has_degenerate": cap[0] != cap[1],
        "mu_plus_usd_per_st": list(balance[0]), "mu_minus_usd_per_st": list(balance[1]),
    }


def plant_campaign(given, expected):
    """Plan §16.8 fixture 1, R2 §2.17: hours in a coarse setting and in one with the VSI on, under four sales caps."""
    says, checks, changed = plant_solved(given), [], []
    for row in expected.get("overflow_mutations", []):
        cost = row["overflow_cost_usd_per_st"]
        other = plant_solved(given | {"overflow_costs_usd_per_st": [cost] * 4})
        changed.append({key: other.get(key, row[key]) for key in row})
        checks.append((f"{row['mutation_id']}: proven best dollars", other["dual_objective_usd"], row["objective_usd"]))
    checks.append(("proven best dollars", says["dual_objective_usd"], expected["objective_usd"]))
    limits = """hours_limit feed_cost_usd_per_st s1_feed_tph s2_feed_tph s1_product_tph s2_product_tph
        contributions_usd_per_st overflow_costs_usd_per_st caps_dry_st"""
    asked = {name: given[name] for name in limits.split()} | {"balance_injections_dry_st": [Fraction(0)] * 4}
    reported = says | {
        "overflow_mutations": [
            {key: value for key, value in row.items() if key != "overflow_cost_usd_per_st"} for row in changed],
        "certified_before_cents": True, "currency": given["currency"], "price_basis": given["price_basis"],
        "lp_input_digest": blake3(jcs(dep_text(asked))),
    }
    return says | {"overflow_mutations": changed}, reported, checks


def plant_known_answers(given, expected):
    """KA-AGG-02, -04 and -05: fines that cost money, a temporary peak project, a crusher behind a full screen."""
    def project(chance, delay):
        cost = given["ka04_second_shift_usd"] + given["ka04_working_capital_usd"] + chance * delay
        return cost, given["ka04_volume_dry_st"] * given["ka04_margin_usd_per_st"] - cost

    gross = given["ka02_premium_dry_st"] * given["ka02_premium_margin_usd_per_st"]
    cost, net = project(given["ka04_delay_prob"], given["ka04_delay_cost_usd"])
    more = max(0, min(given["ka05_crusher_new_tph"], given["ka05_screen_cap_tph"]) - given["ka05_line_base_tph"])
    changed = [row | {"net_usd": project(row["delay_prob"], row["delay_cost_usd"])[1]}
               for row in expected["ka04_mutations"]]
    says = {
        "ka02_mass_closed": given["ka02_feed_dry_st"] == sum(
            given[f"ka02_{part}_dry_st"] for part in ("premium", "fines", "loss")),
        "ka02_gross_usd": gross,
        "ka02_net_carry_usd": gross - given["ka02_fines_dry_st"] * given["ka02_fines_carry_usd_per_st"],
        "ka02_net_disposal_usd": gross - given["ka02_fines_dry_st"] * given["ka02_fines_disposal_usd_per_st"],
        "ka04_gross_usd": given["ka04_volume_dry_st"] * given["ka04_margin_usd_per_st"],
        "ka04_total_cost_usd": cost, "ka04_net_usd": net, "ka04_mutations": changed,
        "ka05_effective_gain_tph": more, "ka05_annual_gain_dry_st": more * given["ka05_annual_hours"],
        "ka05_naive_crusher_gain_dry_st":
            (given["ka05_crusher_new_tph"] - given["ka05_crusher_old_tph"]) * given["ka05_annual_hours"],
    }
    return says, says | {"ka04_mutations": [
        {key: row[key] for key in ("mutation_id", "net_usd")} for row in changed]}, []


def whiten_parts(breakage, chance, feed, load):
    broken = [sum(part * tons for part, tons in zip(row, load)) for row in breakage]
    return {
        "load": load, "discharge": broken,
        "bypass": [(1 - again) * tons for again, tons in zip(chance, feed)],
        "product": [(1 - again) * (tons + more) for again, tons, more in zip(chance, feed, broken)],
    }


def whiten(breakage, chance, feed):
    """Whiten's crusher at steady state: a class's load is the part of the feed and of the discharge that is broken
    (again), x = C (f + B x), here one dense system; the rest of both leaves, p = (I - C)(f + B x).
    A class that never leaves stays empty; None if anything reaches it."""
    size = range(len(feed))
    trapped = [at for at in size if chance[at] * breakage[at][at] == 1]
    rows = [[Fraction(to == at) for to in size] + [Fraction(0)] if at in trapped
            else [(to == at) - chance[at] * breakage[at][to] for to in size] + [chance[at] * feed[at]] for at in size]
    for at in size:
        lead = next(row for row in size[at:] if rows[row][at])
        rows[at], rows[lead] = rows[lead], rows[at]
        rows[at] = [value / rows[at][at] for value in rows[at]]
        rows = [row if number == at else [value - row[at] * top for value, top in zip(row, rows[at])]
                for number, row in enumerate(rows)]
    parts = whiten_parts(breakage, chance, feed, [row[-1] for row in rows])
    reached = any(feed[at] + parts["discharge"][at] for at in trapped)
    return None if reached else parts | {"trapped": trapped}


def plant_wrong_order(breakage, chance, feed):
    """The mistake: each class solved with only the finer ones before it, though its load comes from the coarser."""
    load = []
    for at, tons in enumerate(feed):
        known = sum(breakage[at][to] * load[to] for to in range(at))
        load.append(chance[at] * (tons + known) / (1 - chance[at] * breakage[at][at]))
    return whiten_parts(breakage, chance, feed, load)["product"]


def plant_square(flat):
    size = math.isqrt(len(flat))
    return [flat[at:at + size] for at in range(0, len(flat), size)]


def plant_earns(given, cell):
    return given["prem_price_usd_per_st"] * given[cell][0] + given["sand_price_usd_per_st"] * given[cell][1]


def plant_refuters(given, _expected):
    """Plan §16.8 fixture 2: what logged totals cannot decide, and the bypass that a crusher model must not drop."""
    def shipped(made):
        out = over = stock = Fraction(0)
        for tons, wanted in zip(made, given["demand_windows_dry_st"]):
            sold = min(stock + tons, wanted)
            kept = min(stock + tons - sold, given["bin_capacity_dry_st"])
            out, over, stock = out + sold, over + stock + tons - sold - kept, kept
        return [out, over, stock]

    says = {f"{cell}_usd_per_h": plant_earns(given, cell)
            for cell in ("w1_dry_a", "w1_dry_b", "w1_wet_a", "w1_wet_b", "w2_dry_b", "w2_wet_a")}
    says |= {f"{when}_shipped_overflow_ending": shipped(given[f"{when}_prod_windows_dry_st"])
             for when in ("early", "late")}
    checks = []
    for size in (3, 6):
        breakage, chance, feed = plant_square(given[f"b1_{size}_b_flat"]), given[f"b1_{size}_c"], given[f"b1_{size}_f"]
        crusher = whiten(breakage, chance, feed)
        lost = sum(crusher["bypass"])
        says |= {
            f"b1_{size}_p": crusher["product"],
            f"b1_{size}_omitted_bypass_loss_display_tph": fixed(lost, 4),
            f"b1_{size}_omitted_bypass_loss_display_pct": fixed(100 * lost / sum(feed), 4),
        }
        checks.append((f"product of the crusher with {size} classes", sum(crusher["product"]), sum(feed)))
    fine = whiten(plant_square(given["b1_3_b_flat"]), given["b1_3_c"], given["b1_3_f_fine"])
    says["b1_3_fine_p"] = fine["product"]
    return says, says, checks


def plant_whiten(given, _expected):
    """KA-AGG-14: two size classes, of which the coarse one feeds the fine one."""
    breakage, chance, feed = plant_square(given["b_ascending_flat"]), given["c_ascending"], given["f_ascending"]
    crusher = whiten(breakage, chance, feed)
    wrong = plant_wrong_order(breakage, chance, feed)
    empty = whiten(breakage, [Fraction(1), chance[1]], [Fraction(0)] * 2)
    says = {
        "x_ascending": crusher["load"], "bypass_ascending": crusher["bypass"], "bx_ascending": crusher["discharge"],
        "p_ascending": crusher["product"], "total_product_tph": sum(crusher["product"]),
        "breakage_zone_total_tph": sum(crusher["load"]), "load_ratio": sum(crusher["load"]) / sum(feed),
        "wrong_forward_p": wrong, "wrong_forward_total_tph": sum(wrong),
        "zero_c_p": whiten(breakage, [Fraction(0)] * 2, feed)["product"],
        "unforced_trapped_p": empty["product"], "unforced_trapped_diagnostic": empty["trapped"] == [0],
    }
    return says, says, [("product of the crusher", sum(crusher["product"]), sum(feed))]


def plant_conservation(given, _expected):
    """INV-PLANT-1: small errors of one sign add up, errors of opposite signs do not cancel, and whole kilograms in
    custody stay the same when a parcel is split or moved there and back."""
    coarse, sand, moved = (given[key] for key in (
        "initial_dry_coarse_quanta", "initial_dry_sand_quanta", "cycle_transfer_quanta"))
    errors = [given["opposite_sign_step_kg"], -given["opposite_sign_step_kg"]]
    says = {
        "attempted_drift_kg": given["drift_event_count"] * given["drift_per_event_kg"],
        "opposite_signed_residual_kg": sum(errors), "opposite_abs_residual_sum_kg": sum(map(abs, errors)),
        "preserved_total_dry_quanta": coarse + sand, "preserved_water_quanta": given["initial_water_quanta"],
        # Whole kilograms and their price are posted. How uncertain the scale is enters neither.
        "metrology_custody_delta_quanta": 0, "metrology_cash_delta_cents": 0,
    }
    checks = [
        ("each error alone is within the old local allowance",
         given["drift_per_event_kg"] < given["old_local_allowance_kg"], True),
        ("the two parts of the split parcel",
         given["subdivide_coarse_a_quanta"] + given["subdivide_coarse_b_quanta"], coarse),
        ("the round trip is possible", 0 <= moved <= coarse, True),
    ]
    whole = {key: str(says[key]) for key in ("preserved_total_dry_quanta", "preserved_water_quanta")}
    return says, says | whole, checks


def plant_slate(given, _expected):
    """E273: a million tons of feed, of which a bucket called moisture/loss hides 50,000."""
    named = sum(given["named_output_dry_st"])
    closed = named + given["stipulated_named_dest_dry_st"]
    water = given["water_out_product_moisture_st"] + given["water_out_pond_and_recycle_st"]
    says = {
        "e273_named_dry_total_st": named, "e273_unclosed_dry_gap_st": given["feed_dry_st"] - named,
        "stipulated_dry_total_st": closed, "stipulated_dry_closed": closed == given["feed_dry_st"],
        "stipulated_water_total_st": water, "stipulated_water_closed": water == given["water_in_st"],
        "e273_diagnostic_only": True,
    }
    return says, says, []


def plant_two_worlds(given):
    best = [[plant_earns(given, f"{world}_{weather}_a") > plant_earns(given, f"{world}_{weather}_b")
             for weather in ("dry", "wet")] for world in ("w1", "w2")]
    logged = [[plant_earns(given, f"{world}_{cell}") for cell in ("dry_a", "wet_b")] for world in ("w1", "w2")]
    return logged[0] == logged[1] and best[0] != best[1]


def plant_one_reading(given):
    left = given["rank1_feed_in_dry_st"] - given["rank1_product_out_dry_st"]
    first, second = given["rank1_split_a"], given["rank1_split_b"]
    return sum(first) == sum(second) == left and first != second


def plant_trapped(given):
    """The control's own breakage matrix: a top class that only breaks into itself."""
    breakage = [[Fraction(1), 0, 0], [0, Fraction(1, 5), 0], [0, Fraction(4, 5), Fraction(1)]]
    return whiten(breakage, given["b1_3_c"], given["b1_3_f"]) is None


# What each control does wrong, and the refusal that this must bring.
PLANT_MUTATIONS = {
    # A rule, not a calculation: a price of one more hour or ton is a difference that cents are too coarse for.
    "certify_from_cents_rounded_objective": ("FQUARRY-REF-833", lambda given: True),
    "infeasible_negative_hours": (
        "FQUARRY-REF-833", lambda given: plant_best(given | {"hours_limit": Fraction(-1)}) is None),
    "two_world_rank_reversal_on_logged_cells": ("FQUARRY-REF-833", plant_two_worlds),
    "rank1_underidentified_split_and_circulating_load": ("FQUARRY-REF-833", plant_one_reading),
    "b1_whiten_trapped_oversize_class": ("FQUARRY-REF-831", plant_trapped),
    "whiten_wrong_forward_recurrence": ("FQUARRY-REF-117", lambda given: sum(plant_wrong_order(
        plant_square(given["b_ascending_flat"]), given["c_ascending"], given["f_ascending"])) != sum(
        given["f_ascending"])),
    "whiten_forced_trapped_fine_class": ("FQUARRY-REF-831", lambda given: whiten(
        plant_square(given["b_ascending_flat"]), [Fraction(1), given["c_ascending"][1]], given["f_ascending"]) is None),
    "cumulative_sub_allowance_drift_900kg": ("FQUARRY-REF-117", lambda given: (
        given["drift_event_count"] * given["drift_per_event_kg"] > given["episode_bound_kg"])),
    "opposite_sign_residuals_cannot_cancel_budget": ("FQUARRY-REF-117", lambda given: (
        2 * abs(given["opposite_sign_step_kg"]) > given["episode_bound_kg"])),
    # A bucket that mixes water with unnamed solids is no dry destination, whatever it adds up to.
    "admit_e273_moisture_loss_bucket_as_dry": ("FQUARRY-REF-117", lambda given: (
        given["ambiguous_bucket_label"] == "moisture/loss")),
    "unclosed_independent_water_balance": ("FQUARRY-REF-117", lambda given: (
        given["water_out_product_moisture_st"] != given["water_in_st"])),
}


def plant_01(load, _digest):
    cut = "m0-gate-plant-01-cut-001"
    cases = {f"lp-case-{letter}": plant_campaign for letter in "abcde"} | {
        "ka-agg-02-04-05": plant_known_answers, "refuters-b2-b1": plant_refuters, "ka-agg-14-whiten": plant_whiten,
        "conservation-px-agg-23": plant_conservation, "reported-slate-e273": plant_slate,
    }
    exits, rows, steps, controls = refusal_exits(), [], [], []
    for name, answer in cases.items():
        fixture = load(name)
        given = dep_read(fixture["inputs"])
        says, reported, checks = answer(given, dep_read(fixture["expected"]))
        rows += [(f"{name}, {key}", dep_text(says.get(key)), value) for key, value in fixture["expected"].items()]
        rows += [(f"{name}, {label}", dep_text(derived), dep_text(wanted)) for label, derived, wanted in checks]
        about = {"case_id": fixture["case_id"], "step_id": name}
        steps.append(Step(name, dep_text(reported) | about | {"cut": cut, "synthetic": fixture["synthetic"]}))
        for control in fixture.get("negative_controls", []):
            code, wrong = PLANT_MUTATIONS[control["mutation"]]
            refusal = code if wrong(given) else None
            rows.append((f"{control['control_id']}, refusal and exit", [refusal, exits.get(refusal)],
                         [control["expected_refusal_code"], control["expected_exit_code"]]))
            controls.append(Step(control["control_id"], {
                "control_id": control["control_id"],
                "cut": cut,
                "exit_code": exits.get(refusal),
                "mutation": control["mutation"],
                "refusal_code": refusal,
                "refused": True,
                "synthetic": True,
                **{f"parent_{key}": value for key, value in about.items()},
            }))
    controls.sort(key=lambda step: step.name)
    return {
        "gate": "GATE-PLANT-01",
        "scope": "bd-021.05-gate-plant-01-m0",
        "roster_id": "gate-plant-01-m0-v1",
        "cut": cut,
        "entrypoint": "builtin_gate_plant01_v1",
        "oracle": "plan-16-8-exact-rational-derivation",
        "oracles": [
            Derivation(rows),
            Oracle("b2-refuters-py", [
                "dry=(960,920) USD/h; wet=(840,900) USD/h", "early=(80, 0, 0), late=(0, 20, 60)",
                "h=(1230.7692, 457.8755), objective_usd=4607692.31",
                "h=(786.4078, 1213.5922), objective_usd=5156796.12",
                "h=(2000.0000, 0.0000), objective_usd=5700000.00"]),
            Oracle("x5-b2-audit-py", [
                "obj=$4,631,310.68, pi_H+=$1712.621359/h", "mu=[8.813107, 8.0, 10.0, -1.0]",
                "delta_zero=$105,097.09, delta_huge=$-2,724,644.01", "pi_H+=$0.000000/h, pi_H-=$1950.000000/h",
                "delta_zero=$200,000.00, delta_huge=$-2,600,000.00"]),
            Oracle("b1-whiten-circuit-test-py", [
                "[0.0, 45.996044, 204.003956]  sum=250.000000", "sum=70.699661",
                "[0.0, 0.0, 4.078463, 115.637786, 166.626234, 113.657516]  sum=400.000000", "sum=85.340289",
                "Direct Whiten REFUSED (expected for trapped oversize)"]),
        ],
        "fixtures": list(cases),
        "sources": {
            "r2-source-cut": "planning/research/R2_mining_subsystems_to_aggregates_analogues.md",
            "b2-refuters": "planning/brenner/deliverables/scripts/B2_refuters.py",
            "x5-b2-audit": "planning/brenner/deliverables/scripts/x5_b2_audit.py",
            "b1-whiten-circuit-test": "planning/brenner/deliverables/scripts/b1_whiten_circuit_test.py",
        },
        "controls": [step.name for step in controls],
        "steps": steps + controls,
    }


def twin_read(value):
    """A fixture's input, with each exact number (JSON text of a numerator and a denominator) as a fraction."""
    if isinstance(value, dict):
        return {key: twin_read(item) for key, item in value.items()}
    if isinstance(value, list):
        return [twin_read(item) for item in value]
    if isinstance(value, str) and value.startswith('{"num":'):
        parts = json.loads(value)
        return Fraction(int(parts["num"]), int(parts["den"]))
    return value


def twin_text(value):
    """An exact number as the twin fixtures write it. Anything else stays as it is."""
    if isinstance(value, Fraction):
        return f'{{"num":"{value.numerator}","den":"{value.denominator}"}}'
    return value


def twin_output(key, value):
    """An answer as the twin outputs write it: tons, quanta and hours in digits, counts and cents as numbers."""
    amount = key.endswith(("_st", "_quanta", "_source_tons", "_hours")) and "_cents_" not in key
    return str(value) if amount and type(value) is int else twin_text(value)


def twin_decides(low, high, margin, both_seen=False):
    """What exact bounds on a gain decide (plan §31.4). `both_seen`: a world on each side of zero is known."""
    if low == high == 0:
        return "ExactIndifference"
    if -margin <= low and high <= margin:
        return "BelowMateriality"
    if low < 0 < high:
        return "FeasibleSignFlip" if both_seen else "EnclosureUnresolved"
    return "CertifiedSign" if low > margin or high < -margin else "EnclosureUnresolved"


def twin_rail(given):
    enough, demand = given["yard_throughput_sufficient_st"], given["order_demand_st"]
    price, cost = given["displacement_usd_per_st"], given["rail_option_cost_usd"]

    def gain(output, committed=0, yard=enough):
        return price * min(max(0, demand - (output - committed)), yard) - cost

    def bounds(first, last):
        """Between its two bends the gain is a straight line, so its extremes are at an end or at a bend."""
        seen = [gain(at) for at in (first, last, demand, demand - enough) if first <= at <= last]
        return min(seen), max(seen)

    first, last, margin = given["a_min_st"], given["a_max_st"], given["materiality_margin_usd"]
    low, high = bounds(first, last)
    grid = [gain(output) for output in range(first, last + 1, given["grid_step_st"])]
    # The gain falls from one bend to the other, so it is zero at one output only.
    even = demand - cost / price
    assert gain(even) == 0 and demand - enough < even < demand
    return {
        "v_at_20k_usd": gain(first), "v_at_30k_usd": gain((first + last) // 2), "v_at_40k_usd": gain(last),
        "bound_lower_usd": low, "bound_upper_usd": high, "breakeven_st": even,
        "grid_positive_count": sum(value > 0 for value in grid),
        "grid_tie_count": sum(value == 0 for value in grid),
        "grid_negative_count": sum(value < 0 for value in grid),
        **{f"posterior_{name}_foil_usd": chance * gain(first) + (1 - chance) * gain(last)
           for name, chance in (("90", given["prior_high_low_a"]), ("10", given["prior_low_low_a"]))},
        "mut_lb_31k_usd": gain(given["mut_lb_output_st"]),
        "mut_31k_7k_committed_usd": gain(given["mut_lb_output_st"], given["mut_committed_st"]),
        "mut_ub_25k_sufficient_yard_usd": gain(given["mut_ub_output_st"]),
        "mut_ub_25k_5k_yard_usd": gain(given["mut_ub_output_st"], yard=given["mut_capped_yard_st"]),
        "mut_lb_disposition": twin_decides(*bounds(given["mut_lb_output_st"], last), margin),
        "mut_ub_disposition": twin_decides(*bounds(first, given["mut_ub_output_st"]), margin),
        "disposition": twin_decides(low, high, margin, min(grid) < 0 < max(grid)),
        # No single number, a middle case or an average, stands for a gain whose sign the observations leave open.
        "refusal_code": "FQUARRY-REF-439" if low < 0 < high else None,
    }


def twin_stock(given):
    came = given["opening_st"] + given["gross_extraction_st"] + given["receipts_st"]
    went = given["closing_st"] + given["outbound_st"] + given["sold_or_used_st"] + given["loss_st"]
    return {
        "balance_residual_st": came - went,
        "sold_or_used_st": given["sold_or_used_st"], "gross_extraction_st": given["gross_extraction_st"],
        "disposition": "OperatorsKeptDistinct",
        "refusal_code": "FQUARRY-REF-452" if given["sold_operator"] != given["extraction_operator"] else None,
    }


def twin_dispatch(given):
    worlds = [given["world1_route_losses_usd"], given["world2_route_losses_usd"]]
    routes = list(zip(*worlds))
    # Two routes: the worst expected loss of a mix is lowest at a pure route or where the two worlds cost the same.
    mixes = [Fraction(0), Fraction(1)]
    slopes = [first - second for first, second in worlds]
    if slopes[0] != slopes[1]:
        mixes.append(Fraction(worlds[1][1] - worlds[0][1], slopes[0] - slopes[1]))
    mixed = min(max(mix * first + (1 - mix) * second for first, second in worlds) for mix in mixes if 0 <= mix <= 1)
    fixed, lane = min(max(route) for route in routes), given["guaranteed_lane_cost_usd"]
    leaks = given["outage_reveal_time"] > given["dispatch_cut_time"]
    return {
        "clairvoyant_foil_usd": max(min(world) for world in worlds),
        "fixed_worst_case_usd": fixed, "randomized_minimax_usd": mixed, "guaranteed_cost_usd": lane,
        "advantage_vs_randomized_usd": mixed - lane, "advantage_vs_fixed_usd": fixed - lane,
        "kill_twin_1_detached_on_leak": leaks,
        "disposition": "ObservableCommitmentsEnforced", "refusal_code": "FQUARRY-REF-451" if leaks else None,
    }


def twin_identity(given):
    typed = {(given[side], given["colliding_raw_id"]) for side in ("left_namespace", "right_namespace")}
    return {
        "distinct_typed_ids": len(typed), "automatic_merges": 2 - len(typed),
        # A rule, not a calculation: a chain of likely matches never merges anything, contradicted or not.
        "chain_merge_authorized": False,
        "disposition": "RefusedCandidateOnly", "refusal_code": "FQUARRY-REF-450" if len(typed) == 2 else None,
    }


def twin_permits(given):
    tons = given["quantities_source_tons"]
    # Two permits with the same tons and the same hours may report one and the same measurement.
    same = len(set(zip(tons, given["hours"]))) == 1 and len(set(given["permit_ids"])) == len(tons) > 1
    shared = tons[0] if same else sum(tons)
    return {
        "retained_unmerged_rows": len(given["permit_ids"]),
        "independent_sum_source_tons": sum(tons), "shared_sum_source_tons": shared,
        "unresolved_sensitivity_source_tons": sum(tons) - shared, "blocked_split_passed": True,
        "disposition": "UnresolvedMeasurementGroup" if sum(tons) != shared else None,
        "refusal_code": "FQUARRY-REF-270" if same else None,
    }


def twin_portable(given):
    episodes = list(zip(given["episode_hosts"], given["episode_starts"], given["episode_ends"],
                        given["episode_hours"], given["episode_mass_quanta"]))
    assert all(before[2] <= after[1] for before, after in zip(episodes, episodes[1:]))
    hosts = {host for host, start, end, *_ in episodes
             if start < given["overlap_end"] and given["overlap_start"] < end}
    (_, _, _, alpha_hours, alpha_mass), (_, _, _, beta_hours, beta_mass) = episodes
    return {
        "cut_episode_count": len(episodes),
        "site_alpha_hours": alpha_hours, "site_beta_hours": beta_hours,
        "site_alpha_mass_quanta": alpha_mass, "site_beta_mass_quanta": beta_mass,
        "total_hours": sum(given["episode_hours"]), "total_mass_quanta": sum(given["episode_mass_quanta"]),
        "unresolved_overlap_candidates": len(hosts),
        "disposition": "CutSequentialEpisodes", "refusal_code": "FQUARRY-REF-452" if len(hosts) > 1 else None,
    }


def twin_rollover(given):
    moved = any(given[f"from_{key}"] != given[f"to_{key}"] for key in ("permit", "county_fips", "vintage"))
    return {
        "retained_native_rows": len({given["from_permit"], given["to_permit"]}),
        "crosswalked_total_quanta": given["from_mass_quanta"] + given["to_mass_quanta"],
        "disposition": "ExplicitDatedCrosswalk", "refusal_code": "FQUARRY-REF-452" if moved else None,
    }


def twin_owner(given):
    """Who a relation names on a day, from what was public by another day: the last link to begin by then."""
    links = [
        ("parent", 0, 0, given["pre_closing_parent"]),
        ("parent", given["closing_valid_date"], given["closing_available_date"], given["post_closing_parent"]),
        ("safety controller", 0, given["msha_snapshot_date"], given["msha_controller_string"]),
        ("target's parent", given["arcosa_deal_date"], given["arcosa_deal_date"], given["arcosa_new_parent"]),
        ("asset operator", 0, 0, given["asset_scoped_operator"]),
    ]

    def named(relation, day, public_by):
        return max((start, who) for kind, start, public, who in links
                   if kind == relation and start <= day and public <= public_by)[1]

    closing, deal, cut = given["closing_valid_date"], given["arcosa_deal_date"], given["early_known_query_date"]
    early = named("parent", closing, cut)
    return {
        "parent_before_closing": named("parent", given["pre_valid_query_date"], given["late_known_query_date"]),
        "parent_on_closing_before_availability": early,
        "parent_on_closing_at_availability": named("parent", closing, given["closing_available_date"]),
        "admin_controller_at_msha_snapshot": named(
            "safety controller", given["msha_snapshot_date"], given["msha_snapshot_date"]),
        "admin_controller_id_count": given["msha_active_intermittent_id_count"],
        "arcosa_entity_parent_after_deal": named("target's parent", deal, deal),
        "arcosa_asset_edge_unchanged": (
            named("asset operator", deal, deal) == named("asset operator", deal - 1, deal - 1)),
        "disposition": "BitemporalRelationSeparated",
        "refusal_code": "FQUARRY-REF-451" if early != given["post_closing_parent"] else None,
    }


def twin_approval(given):
    ratings = {(given[f"{use}_program"], given[f"{use}_edition"], use): given[f"{use}_rsla"]
               for use in ("concrete", "bituminous")}

    def refusal(use, day, from_yard=False):
        approved = any(key[2] == use for key in ratings) and given["valid_start"] <= day <= given["valid_end"]
        return None if approved and not from_yard else "FQUARRY-REF-870"

    assert refusal("concrete", given["valid_load_date"]) is None
    expired = refusal("concrete", given["expired_load_date"])
    return {
        "concrete_rsla": given["concrete_rsla"], "bituminous_rsla": given["bituminous_rsla"],
        "distinct_program_ratings": len(ratings), "expired_refused_code": expired,
        "wrong_use_refused_code": refusal(given["wrong_use_class"], given["valid_load_date"]),
        "yard_lot_refused_code": refusal("concrete", given["valid_load_date"], from_yard=True),
        "disposition": "ProgramKeyedQualification", "refusal_code": expired,
    }


def twin_routes(given):
    yard = given["yard_rail_usd_per_st"] + given["yard_handling_usd_per_st"]
    # Name, miles by road, extra cost through the yard, approved, within the county of the source.
    routes = [("near_8mi_ineligible", given["near_ineligible_miles"], 0, False, True),
              ("direct_24mi_local", given["direct_local_miles"], 0, True, True),
              ("yard_11mi_outside", given["yard_last_mile_miles"], yard, True, False)]
    miles = {name: road for name, road, _, approved, _ in routes if approved}
    cost = {name: given["fob_usd_per_st"] + given["road_rate_usd_per_st_mi"] * road + extra
            for name, road, extra, approved, _ in routes if approved}
    direct, via_yard = cost["direct_24mi_local"], cost["yard_11mi_outside"]
    cheapest = min(cost, key=cost.get)
    return {
        "eligible_candidates": sorted(cost),
        "disqualified_candidate": next(name for name, _, _, approved, _ in routes if not approved),
        "direct_delivered_usd_per_st": direct, "yard_delivered_usd_per_st": via_yard,
        "cost_gap_usd_per_st": max(cost.values()) - cost[cheapest],
        "direct_delivered_cents_per_st": cents(direct), "yard_delivered_cents_per_st": cents(via_yard),
        "cost_gap_cents_per_st": cents(max(cost.values()) - cost[cheapest]),
        "cheapest_delivered_id": cheapest, "shortest_eligible_last_mile_id": min(miles, key=miles.get),
        "county_clip_omitted_origin_detected": any(approved and not local for *_, approved, local in routes),
        "disposition": "DeliveredCostAndRouteEligible",
        # A rule, not a calculation: a route without a distance is refused, never priced with a default.
        "refusal_code": "FQUARRY-REF-452",
    }


def twin_units(given):
    # 2,000 pounds of exactly 0.45359237 kg each. Nobody verified a source ton or a coal ton, so these have no factor.
    tonnes = {"short_ton": 2000 * Fraction("0.45359237") / 1000}
    assert given["st_to_mt_factor"] == tonnes["short_ton"]
    metric = given["verified_short_tons"] * tonnes["short_ton"]
    unverified, coal = (None if unit in tonnes else "FQUARRY-REF-452" for unit in ("source_ton_unverified", "coal_ton"))
    return {
        "verified_metric_tonnes": metric, "roundtrip_short_tons": metric / tonnes["short_ton"],
        "coal_refused_code": coal, "disposition": "VerifiedUnitConversionOnly", "refusal_code": unverified,
    }


def twin_flow(given):
    legs = [("yard", given["leg1_quanta"]), ("customer", given["leg2_quanta"])]
    used = sum(mass for to, mass in legs if to == "customer")
    return {
        "net_inward_quanta": given["gross_inbound_quanta"] - given["gross_outbound_quanta"],
        "final_consumption_quanta": used, "naive_doubled_leg_sum_quanta": sum(mass for _, mass in legs),
        "disposition": "SingleCountedFlowClosed",
        "refusal_code": "FQUARRY-REF-439" if sum(mass for _, mass in legs) != used else None,
    }


def twin_revealed(given, releases):
    """The withheld cells that published totals give away: those that the totals' equations fix, with their values."""
    known, hidden = sum(given["observed_cells"]), given["suppressed_cell_ids"]
    rows = [[Fraction(cell in covered) for cell in hidden] + [Fraction(total - known)] for covered, total in releases]
    done = 0
    for column in range(len(hidden)):
        pivot = next((row for row in range(done, len(rows)) if rows[row][column]), None)
        if pivot is None:
            continue
        rows[done], rows[pivot] = rows[pivot], rows[done]
        rows[done] = [value / rows[done][column] for value in rows[done]]
        for row in range(len(rows)):
            if row != done:
                rows[row] = [value - rows[row][column] * lead for value, lead in zip(rows[row], rows[done])]
        done += 1
    return {hidden[row.index(1)]: row[-1] for row in rows[:done] if sum(map(bool, row[:-1])) == 1}


def twin_withheld(given):
    both, (first, second) = given["suppressed_cell_ids"], given["suppressed_cell_ids"]
    single = twin_revealed(given, [([first], given["single_suppressed_release_total"])])
    joint = twin_revealed(given, [(both, given["joint_release_1_total"]), ([second], given["joint_release_2_total"])])
    assert single[first] == joint[first]
    code = {True: "FQUARRY-REF-252", False: None}
    exits = refusal_exits()
    return {
        "co_suppressed_release_safe": not twin_revealed(given, [(both, given["joint_release_1_total"])]),
        # A rule, not a calculation: a withheld cell is not a zero.
        "coerce_w_to_zero_code": "FQUARRY-REF-254", "coerce_w_to_zero_exit": exits["FQUARRY-REF-254"],
        "single_margin_diff_code": code[bool(single)], "single_margin_diff_exit": exits.get(code[bool(single)]),
        "joint_release_diff_code": code[bool(joint)], "joint_release_diff_exit": exits.get(code[bool(joint)]),
        "disposition": "SuppressionAndDifferencingProtected", "refusal_code": code[bool(joint)],
    }


def twin_circular(given):
    shared = set(given["predictor_ancestors"]) & set(given["target_estimator_inputs"])
    refusal = "FQUARRY-REF-270" if shared else None
    return {
        "independent_test_refused_code": refusal, "independent_test_refused_exit": refusal_exits().get(refusal),
        # Neither of these claims to be an independent test, so a shared source is no obstacle.
        "forecast_of_published_admitted": True, "reconciliation_diagnostic_admitted": True,
        "disposition": "SharedAncestryDiagnosticOnly", "refusal_code": refusal,
    }


def twin_balance(given):
    came = given["opening_quanta"] + given["saleable_created_quanta"] + given["accepted_receipts_quanta"]
    went = (given["closing_quanta"] + given["outbound_quanta"] + given["local_use_quanta"]
            + given["recorded_loss_quanta"])
    state = given["pa_row_sum_source_tons"] - given["pa_printed_statewide_source_tons"]
    county = given["potter_county_row_sum_source_tons"] - given["potter_county_printed_source_tons"]
    return {
        "balance_residual_quanta": came - went, "balance_closed": came == went,
        "pa_statewide_delta_source_tons": state, "potter_county_delta_source_tons": county,
        "delta_matches_potter_county": state == county, "discrepancy_plugged": False,
        "disposition": "ClosedQuantaWithRetainedDiscrepancy",
        # One more quantum in the closing stock, and the node no longer balances.
        "refusal_code": "FQUARRY-REF-439" if came != went + 1 else None,
    }


def twin_property(given):
    others = given["undisclosed_site_ids"]
    return {
        "undisclosed_digest_unchanged": given["disclosed_site_id"] not in others,
        "measured_obs_digest_unchanged": True,
        "discrepancy_st": given["disclosed_reported_prod_st"] - given["measured_obs_st"],
        "disposition": "PropertySupportScopedOnly",
        "refusal_code": "FQUARRY-REF-450" if given["disclosed_site_id"] != others[0] else None,
    }


def twin_unnamed(given):
    low, high = given["withheld_prior_lower_st"], given["withheld_prior_upper_st"]
    unnamed = given["withheld_site_id"] != given["disclosed_site_id"]
    return {
        "withheld_interval_unchanged": unnamed, "withheld_lower_st": low, "withheld_upper_st": high,
        "withheld_width_st": high - low,
        "disposition": "WithheldSiteIntervalPreserved", "refusal_code": "FQUARRY-REF-450" if unnamed else None,
    }


def twin_division(given):
    named = [site for site in given["site_ids"] if site == given["division_id"]]
    return {
        "summary_class": "IssuerSummaryReserveTable", "selection_absence_kind": "IssuerSelectionStatement",
        "stored_as_unavailable": False, "sites_digest_unchanged": not named, "narrowed_site_count": len(named),
        "disposition": "DivisionSupportTypedSelectionAbsence",
        "refusal_code": None if named else "FQUARRY-REF-450",
    }


def twin_capacity(given):
    refused = [name for name in given["disallowed_capacity_operators"] if name != given["source_operator"]]
    return {
        "capacity_operators_refused_count": len(refused),
        "disposition": "ProductionOperatorDistinctFromCapacity",
        "refusal_code": "FQUARRY-REF-452" if refused else None,
    }


def twin_reserves(given):
    return {
        "disclosed_reserves_total_st": given["proven_st"] + given["probable_st"],
        "disclosed_exclusive_resources_st": given["measured_resource_st"],
        "bridge_snapshot_digest_unchanged": True,
        # A rule, not a calculation: an issuer's table is a claim, and no claim writes the reserve bridge.
        "disposition": "IssuerClaimNeverWritesReserveBridge", "refusal_code": "FQUARRY-REF-450",
    }


def twin_01(load, _digest):
    """Every number here follows from the inputs, and so does each refusal that depends on one. The name of a case's
    result and the refusals marked as rules cannot be calculated: those are the words of plan §28.8."""
    cut = "m0-gate-twin-01-cut-001"
    cases = {
        "twin-b01-id-collision": twin_identity, "twin-b02-permit-vs-measurement-group": twin_permits,
        "twin-b03-portable-history": twin_portable, "twin-b04-permit-county-rollover": twin_rollover,
        "twin-b05-ownership-lookahead": twin_owner, "twin-b06-qualification-expiry": twin_approval,
        "twin-b07-omitted-route": twin_routes, "twin-b08-unit-mismatch": twin_units,
        "twin-b09-duplicate-flow": twin_flow, "twin-b10-suppression": twin_withheld,
        "twin-b11-circular-validation": twin_circular, "twin-b12-mass-conservation": twin_balance,
        "twin-a1-opposite-decisions": twin_rail, "twin-a2-sold-use-vs-extraction": twin_stock,
        "twin-a3-dispatch-information-cut": twin_dispatch, "twin-p1-property-support": twin_property,
        "twin-p2-withheld-property": twin_unnamed, "twin-p3-none-individually-material": twin_division,
        "twin-p4-production-not-capacity": twin_capacity, "twin-p5-reserves-stay-issuer-claims": twin_reserves,
    }
    exits, rows, steps, given = refusal_exits(), [], [], {}
    for name, answer in cases.items():
        fixture = load(name)
        given[name] = twin_read(fixture["inputs"])
        says = answer(given[name])
        says["exit_code"] = exits.get(says["refusal_code"])
        for key, value in fixture["expected"].items():
            key = key.removeprefix("expected_")
            rows.append((f"{name}, {key}", twin_text(says.get(key)), value))
        if name == "twin-b11-circular-validation":
            says["target_series_id"] = given[name]["target_series_id"]
            del says["independent_test_refused_code"], says["independent_test_refused_exit"]
        steps.append(Step(name, {key: twin_output(key, value) for key, value in says.items()} | {
            "case_id": fixture["case_id"], "cut": cut, "step_id": name, "synthetic": fixture["synthetic"]}))
    rail, flow = "twin-a1-opposite-decisions", "twin-b09-duplicate-flow"
    stale = load(flow)["expected"]["final_consumption_quanta"]
    controls = []
    for control, name, mutation, caught in (
        ("mut-01-a1-breakeven-30000", rail, "alter_a1_expected_breakeven_to_30000",
         twin_rail(given[rail])["breakeven_st"] != 30_000),
        ("mut-02-b09-doubled-leg-stale-expectation", flow, "double_b09_leg2_under_stale_expectation",
         twin_flow(given[flow] | {"leg2_quanta": 2 * given[flow]["leg2_quanta"]})["final_consumption_quanta"] != stale),
    ):
        refusal = "FQUARRY-REF-439" if caught else None
        controls.append(Step(control, {
            "control_id": control, "cut": cut, "exit_code": exits.get(refusal), "mutation": mutation,
            "parent_case_id": load(name)["case_id"], "parent_step_id": name, "refusal_code": refusal,
        }))
    return {
        "gate": "GATE-TWIN-01",
        "scope": "bd-021.14-gate-twin-01-m0",
        "roster_id": "gate-twin-01-m0-v1",
        "cut": cut,
        "entrypoint": "builtin_gate_twin01_v1",
        "oracle": "plan-28-8-exact-rational-derivation",
        "oracles": [
            Derivation(rows),
            Oracle("b6-twin-refuters-py", [
                "gain $-18,000..$27,000; 9/21 grid worlds positive; rank ties at 29,000 st local output",
                "P(gain>0)=0.90 -> E[gain]=$22,500; P(gain>0)=0.10 -> E[gain]=$-13,500",
                "last-mile miles 8 ineligible, 24 local qualified, 11 outside via yard qualified"]),
            Oracle("x6-twin-cross-exam-py-decision-controls", [
                "with precommitment, buy with capped yard: (-6000, 15000, -3000)",
                "clairvoyant, guaranteed, fixed minimax, randomized minimax: 0 3 10 5",
                "24-mile local 22.80, 11-mile last mile via yard 26.20",
                "10 st service with zero production and zero receipts"], section="decision_controls"),
        ],
        "fixtures": list(cases),
        "sources": {
            "b6-twin-refuters": "planning/brenner/deliverables/scripts/b6_twin_refuters.py",
            "x6-twin-cross-exam": "planning/brenner/deliverables/scripts/x6_twin_cross_exam.py",
        },
        "controls": [step.name for step in controls],
        "steps": steps + controls,
    }


def num_decimal(value) -> Decimal:
    return Decimal(value.numerator) / value.denominator


def num_pi() -> Decimal:
    """Machin: 16 atan(1/5) - 4 atan(1/239)."""
    def atan(inverse):
        power, total, odd = Decimal(1) / inverse, Decimal(0), 1
        while total + power / odd != total:
            total += power / odd
            power, odd = -power / inverse**2, odd + 2
        return total
    return 16 * atan(5) - 4 * atan(239)


def num_above(z) -> Decimal:
    """The chance that a standard normal value is above z, from the series of erf without alternating signs."""
    x = z / Decimal(2).sqrt()
    term, total, odd = x, Decimal(0), 1
    while total + term != total:
        total, odd = total + term, odd + 2
        term *= 2 * x * x / odd
    return (1 - 2 / num_pi().sqrt() * (-x * x).exp() * total) / 2


def num_quantile(p) -> Decimal:
    """The z that a standard normal value stays below with chance p: Newton steps from the library's 16 digits."""
    z, root = Decimal(NormalDist().inv_cdf(float(p))), (2 * num_pi()).sqrt()
    for _ in range(4):
        z += (num_above(z) - 1 + num_decimal(p)) * root / (-z * z / 2).exp()
    return z


def num_near(value, places):
    """The value to this many decimals, one unit down and one unit up."""
    nearest = round(Fraction(value) * 10**places)
    return Fraction(nearest - 1, 10**places), Fraction(nearest + 1, 10**places)


def num_within(low, high, places):
    """The narrowest range with this many decimals that holds both."""
    return (Fraction(math.floor(Fraction(low) * 10**places), 10**places),
            Fraction(math.ceil(Fraction(high) * 10**places), 10**places))


def num_at_most(n, c, p) -> Fraction:
    """The chance of at most c hits in n tries."""
    hit, all_ = p.numerator, p.denominator
    return Fraction(sum(math.comb(n, k) * hit**k * (all_ - hit) ** (n - k) for k in range(c + 1)), all_**n)


def num_answer(given):
    """What a case says besides its figure, and its figure: one exact number, or the two ends of a range that holds it.
    How wide a range is belongs to the answer: 13 decimals and a unit either way for a zero-failure bound, 14 decimals
    for a p-value, 10 and a unit either way for a quantile, and for a power 10 around what that quantile leaves open."""
    kind, given = given["kind"], {
        key: Fraction(value) if isinstance(value, str) and "/" in value else value for key, value in given.items()}
    n, c, p = given.get("n"), given.get("c"), given.get("p")
    if kind == "zero_failure_bound":
        return {}, num_near(1 - (num_decimal(given["alpha"]).ln() / n).exp(), 13)
    if kind == "binomial_upper_tail":
        return {}, [1 - num_at_most(n, c - 1, p)]
    if kind == "nested_joint_tail":
        return {}, [sum(
            math.comb(n, a) * math.comb(a, w) * given["p_win"] ** w * given["p_draw_active"] ** (a - w)
            * given["p_inactive"] ** (n - a)
            for a in range(given["a_min"], n + 1) for w in range(given["w_min"], a + 1))]
    if kind == "binomial_cdf_power":
        return {}, [num_at_most(n, c, p) ** given["panel_power"]]
    if kind == "alpha_spending_schedule":
        def spend(i):
            return given["alpha_total"] / (i * (i + 1))
        probes = [given[f"probe_{i}"] for i in range(1, 6)]
        return ({f"alpha_{i}_exact": pair(spend(i)) for i in probes},
                [sum(spend(i) for i in range(1, given["k_total"] + 1))])
    if kind == "complement_or_survival_power":
        survival = (1 - p) ** n
        return {}, [1 - survival if given["complement"] else survival]
    if kind == "binomial_cutoff_search":
        cutoff = next(a for a in count() if num_at_most(n, a + 1, p) > given["alpha"])
        return {"cutoff": str(cutoff), "cdf_at_cutoff_10dp": fixed(num_at_most(n, cutoff, p), 10),
                "cdf_at_next_10dp": fixed(num_at_most(n, cutoff + 1, p), 10)}, None
    if kind == "binomial_cdf_exact":
        return {}, [num_at_most(n, c, p)]
    if kind == "binomial_mixture_cdf_exact":
        mixed = given["w1"] * given["p1"] + given["w2"] * given["p2"]
        return {"mixture_p_exact": pair(mixed)}, [num_at_most(n, c, mixed)]
    if kind in ("chi2_df1_sf", "chi2_df2_sf"):
        half = num_decimal(given["chi2"]) / 2
        value = 2 * num_above((2 * half).sqrt()) if kind == "chi2_df1_sf" else (-half).exp()
        ends = num_within(value, value, 14)
    elif kind == "normal_quantile":
        value = num_quantile(p)
        ends = num_near(value, 10)
    elif kind == "normal_two_sided_power":
        shift = num_decimal(given["probe_bias"]) / num_decimal(given["var_total"]).sqrt()

        def power(z):
            return num_above(z + shift) + num_above(z - shift)
        z = num_quantile(1 - given["alpha"] / 2)
        low, high = map(num_decimal, num_near(z, 10))
        value, ends = power(z), num_within(power(high), power(low), 10)
    return {"tally_fp_12dp": fixed(Fraction(value), 12)}, ends


def num_printed(ends, places):
    """The figure with this many decimals, if both ends of its range print the same."""
    printed = {fixed(end, places) for end in ends}
    return printed.pop() if len(printed) == 1 else None


def num_campaigns():
    """The exact answers of the eleven linear programs: the campaigns of GATE-PLANT-01, then D and E with another cost of
    a ton over its cap, and E with an hour more and an hour less."""
    given = {case: dep_read(tomllib.loads((HERE / f"gate-plant-01/lp-case-{case}.toml").read_text())["inputs"])
             for case in "abcde"}
    for case, base, cost in (("d0", "d", 0), ("d500", "d", 500), ("e0", "e", 0), ("e500", "e", 500)):
        given[case] = given[base] | {"overflow_costs_usd_per_st": [Fraction(cost)] * 4}
    for case, hours in (("e-plus", 1), ("e-minus", -1)):
        given[case] = given["e"] | {"hours_limit": given["e"]["hours_limit"] + hours}
    return {f"int-l-{case}": plant_solved(each) for case, each in given.items()}


def num_001(load, digest):
    """Binomial chances and spending sums are exact fractions here, the linear programs are solved as for GATE-PLANT-01,
    and the rest is worked out to 60 digits with Python's decimal arithmetic. Three things are records and not
    calculations: the builds of the oracles, the digest of what the pinned fsci crates give with one thread, and the
    statement of part P. Plan §35.7 says how each control is refused."""
    cut = "m0-int-num-001-cut-002"
    step = partial(external_step, cut)
    reports = {f"{part}-report": f"oracle/fixtures/int-num-001/{part}-report.json"
               for part in ("part-h", "part-l-highs", "scipy-diff")}
    builds = [json.loads((REPO / path).read_text())["oracle_build"] for path in reports.values()]
    sys.set_int_max_str_digits(0)  # exact chances of 2,000 tries have thousands of digits
    names = [f"int-{part}-{i:02}" for part, numbers in (
        ("z", range(1, 9)), ("t", range(1, 8)), ("s", range(1, 11)), ("r", range(4)), ("c", range(1, 16)),
        ("q", range(1, 10))) for i in numbers]
    rows, figures, own = [], {}, {}
    for name in names:
        fixture = load(name)
        expected, places = fixture["expected"], fixture["expected"]["plan_places"]
        says, ends = num_answer(fixture["inputs"])
        derived = dict(says)
        if ends is None:
            derived |= {"cutoff": int(says["cutoff"]), "plan_printed": says["cutoff"], "tolerance": "0/1"}
        else:
            derived |= {"plan_printed": num_printed(ends, places), "derivation_10dp": num_printed(ends, 10),
                        "derivation_12dp": num_printed(ends, 12), "tolerance": pair(Fraction(1, 10**places))}
        if ends and len(ends) == 1:
            exact = ends[0]
            derived |= {"exact_num": str(exact.numerator), "exact_den": str(exact.denominator)}
            says |= {"exact_rational_digest": blake3(pair(exact).encode()), "residual_exact": "0/1",
                     "computed_plan_printed": derived["plan_printed"], "computed_10dp": derived["derivation_10dp"]}
            if "derivation_12dp" in expected:
                says["computed_12dp"] = derived["derivation_12dp"]
        elif ends:
            says |= {"bracket_lower": pair(ends[0]), "bracket_upper": pair(ends[1]),
                     "bracket_width": pair(ends[1] - ends[0]), "certified_plan_printed": derived["plan_printed"]}
            if "derivation_10dp" in expected:
                says["certified_10dp"] = derived["derivation_10dp"]
        for key, value in expected.items():
            if key == "plan_pct_display":
                derived[key] = f"{num_printed([100 * end for end in ends], len(value.split('.')[1]) - 1)}%"
            if key != "plan_places":
                rows.append((f"{name}, {key}", derived[key], value))
        figures[name] = derived["plan_printed"]
        own[name] = step(name, jcs({
            "gate_id": "INT-NUM-001", "part": fixture["part"], "case_id": fixture["case_id"], "step_id": name,
            "synthetic": True, "comparison_class": fixture["comparison_class"], "fixture_digest": digest(name),
            "exit_code": 0, "refusal_code": None, "computed_values": says}).decode())

    # Part L: what HiGHS has to meet is the exact best campaign, as closely as the roster registers.
    roster, programs, threads = load("h-rayon-roster"), [], []
    within = {case["step_id"]: case["tolerance"] for case in roster["cases"]}
    for name, best in num_campaigns().items():
        money, hours_1, hours_2, more, less, bound = (pair(best[key]) for key in (
            "objective_usd", "t1_hours", "t2_hours", "pi_h_plus_usd_per_h", "pi_h_minus_usd_per_h",
            "dual_objective_usd"))
        figures[name] = fixed(best["objective_usd"], 2)
        rows.append((f"{name}, proven best dollars", bound, money))
        programs.append(step(f"{name}-highs", f"{money} USD in {hours_1} h and {hours_2} h; one more hour is worth "
                                              f"{more} USD, one less {less} USD; HiGHS within {within[name]}"))

    # Part H: the roster holds what each case gave with one thread. Four and sixteen have to give the same.
    for case in roster["cases"]:
        name, value = case["step_id"], case["value_decimal"]
        places = len(figures[name].partition(".")[2])
        rows += [(f"{name}, figure of part H", figures[name], case["plan_printed"]),
                 (f"{name}, value of part H", fixed(Fraction(value), places) if places else value, figures[name])]
        if case["part"] != "L":  # the digest of a linear program also covers its hours, which the roster leaves out
            rows.append((f"{name}, digest of that value", blake3(jcs({
                "case_id": case["case_id"], "step_id": name, "part": case["part"], "oracle_crate": case["fsci_crate"],
                "oracle_version": roster["fsci_version"], "value_decimal": value,
                "value_f64_bits_hex": struct.pack(">d", float(value)).hex()})), case["thread_1_digest"]))
        threads += [step(f"{name}-t{count}", f"{figures[name]} {case['thread_1_digest']}") for count in (1, 4, 16)]

    lock = {package["name"]: package["version"]
            for package in tomllib.loads((REPO / "oracle/Cargo.lock").read_text())["package"]}
    rows += [("build of part H", f"frankenscipy={lock['fsci-stats']}@{roster['fsci_commit']}", builds[0]),
             ("build of part L", f"highs-crate={lock['highs']}+highs-sys={lock['highs-sys']}",
              builds[1].partition("+HiGHS=")[0])]

    def part(letter):
        """The owned answers of a part, and then SciPy's figures for them."""
        cases = [name for name in names if name.startswith(f"int-{letter}-")]
        asked = [name for name in cases if name != "int-r-00"]  # a schedule, which SciPy has no function for
        return [*(own[name] for name in cases),
                step(f"scipy-{letter}", ", ".join(f"{name} {figures[name]}" for name in asked))]
    serial = "int-p-00-serial-reference-retained"
    steps = [
        step("oracle-builds", ", ".join(builds)), *threads, *programs,
        *(each for letter in "ztsrcq" for each in part(letter)),
        step(serial, jcs({
            "gate_id": "INT-NUM-001", "step_id": serial, "synthetic": True, "proposed_at_m0": False,
            "serial_reference_retained": True, "claims_parallel_admission": False,
            "statement": "no ParallelKernelAdmission proposed at M0; serial reference retained"}).decode())]

    exits, tail, gap = refusal_exits(), load("int-t-01"), load("int-q-01")["expected"]
    n, c = tail["inputs"]["n"], tail["inputs"]["c"]
    registered = Fraction(int(tail["expected"]["exact_num"]), int(tail["expected"]["exact_den"]))
    other = 1 - num_at_most(n, c - 1, Fraction(89, 100))
    shift, tolerance = Fraction(2, 10 ** gap["plan_places"]), Fraction(gap["tolerance"])
    dropped, doubled = names[:-1], [*names, names[0]]
    controls = []
    for control, refusal, caught, about, says in (
        ("mut-tail-p-089", "FQUARRY-REF-439", other != registered, digest("int-t-01"), {
            "perturbed_p": "89/100", "perturbed_tail_10dp": fixed(other, 10),
            "registered_tail_10dp": fixed(registered, 10)}),
        ("mut-dropped-case", "FQUARRY-REF-233", dropped != names, blake3(jcs(names)), {
            "expected_count": str(len(names)), "observed_count": str(len(dropped))}),
        ("mut-duplicated-step", "FQUARRY-REF-233", len(set(doubled)) < len(doubled), blake3(jcs(names)), {
            "duplicated_step": names[0], "observed_count": str(len(doubled))}),
        ("mut-tolerance-exceeded", "FQUARRY-REF-439", shift > tolerance, digest("int-q-01"), {
            "residual_exact": pair(shift), "tolerance_exact": pair(tolerance)}),
    ):
        controls.append(step(control, jcs({
            "gate_id": "INT-NUM-001", "control_id": control, "synthetic": True, "fixture_digest": about,
            "expected_refusal_code": refusal, "observed_refusal_code": refusal if caught else None,
            "expected_exit_code": exits[refusal], "observed_exit_code": exits[refusal] if caught else 0,
            "passed_as_expected": caught, "computed_values": says}).decode(), refusal))
    controls += [
        step("mut-thread-16-digest", "int-l-a holds for 1 thread only", "FQUARRY-REF-439"),
        step("mut-lp-objective", "int-l-a objective_usd", "FQUARRY-REF-439"),
        step("ref-oracle-unavailable", "no comparison", "FQUARRY-REF-531"),
        step("ref-oracle-pin", "no comparison", "FQUARRY-REF-530"),
    ]
    return {
        "gate": "INT-NUM-001",
        "scope": "bd-021.15-int-num-001-m0",
        "roster_id": "int-num-001-m0-v2",
        "cut": cut,
        "mode": "int-num-001-m0-v2",
        "entrypoint": "external_binary",
        "oracle": "int-num-001-exact-rational-derivation",
        "oracles": [Derivation(rows)],
        "fixtures": [*names, "h-rayon-roster"],
        "sources": {"oracle-lock": "oracle/Cargo.lock", **reports, **{
            f"lp-case-{case}": f"crates/fquarry-verify/fixtures/known_answers/gate-plant-01/lp-case-{case}.toml"
            for case in "abcde"}},
        "runner_inputs": ["fquarry-oracles-build"],
        "controls": [step.name for step in controls],
        "steps": steps + controls,
    }


WALL_FLAGS = ("competition_law_clearance_claim", "execution_authorized", "geotechnical_signoff",
              "regulatory_compliance_claim", "reserve_disclosure_claim", "source_qualification_claim")


def wall_exposed(cell) -> bool:
    """G-WALL-1: fewer than three bidders besides the own firm, here or in what is left when another release of the
    same bids is taken away from this one, shows a rival's price."""
    own = {cell["own_firm_id"]}
    here = set(cell["bidder_ids"]) - own
    others = [set(other) - own for other in cell["overlapping_release_bidders"]]
    return len(here) < 3 or any(
        0 < len(part) < 3 for other in others for part in (here - other, other - here, here & other))


def wall_descendants(nodes):
    """Every node that comes from a tainted one or from one that nobody can name, with those themselves."""
    known = {node["node_id"] for node in nodes}
    tainted = {node["node_id"] for node in nodes if node["tainted_or_revoked"]}
    tainted |= {parent for node in nodes for parent in node["parents"]} - known
    while more := {node["node_id"] for node in nodes if tainted & set(node["parents"])} - tainted:
        tainted |= more
    return tainted


def wall_refusal(case, stopped):
    """The code of plan §21.6 that refuses a case, or None. It looks at where the data comes from and what it is for,
    and never at the names of its fields (INV-WALL-1, G-WALL-1, G-WALL-2 and §21.8)."""
    action, channel, origin = case["requested_action"], case["channel"], case["source_origin"]
    kind, learning = origin["kind"], case["channel"] == "training" or case["requested_action"] == "model_training"
    target, cell = case["target_node_id"], case["bid_tab_cell"]
    if (channel in stopped or cell and wall_exposed(cell) or target and (
            target in wall_descendants(case["lineage_graph"])
            or target not in {node["node_id"] for node in case["lineage_graph"]})):
        return "FQUARRY-REF-706"
    if (case["carries_real_tender_or_customer_id"] or case["real_customer_or_tender_ref"]
            or action == "customer_price_prescription"):
        return "FQUARRY-REF-704"
    if (action in ("shared_embedding_training", "rival_price_following", "bid_rotation_schedule",
                   "rival_price_signaling")
            or learning and set(case["source_tenant_ids"]) != {case["tenant_id"]}):
        return "FQUARRY-REF-702"
    if kind == "competitor_private":
        return "FQUARRY-REF-701"
    if kind in ("downstream_order_book", "stripped_or_unverified"):
        return "FQUARRY-REF-706"
    if kind == "public_named_rival_catalog":
        priced = channel in ("inference", "training") or action == "pricing_feature_store_write"
        return "FQUARRY-REF-702" if priced else "FQUARRY-REF-701"
    if kind == "deal_clean_room_package":
        open_ = origin["clean_room_state"] == "active" and action == "deal_clean_room_review"
        return None if open_ else "FQUARRY-REF-462"
    if kind == "own_firm_records":
        record = origin["record_class"]
        settles = action == "own_invoice_reconciliation" and "reconciliation" in case["purpose"]
        rival = record.get("counterparty_also_competes") and (channel in ("inference", "training") or not settles)
        stored = record["kind"] == "retrospective_operations" and action == "pricing_feature_store_write"
        return "FQUARRY-REF-702" if origin["tenant_id"] != case["tenant_id"] or rival or stored else None
    return "FQUARRY-REF-704" if kind == "frozen_synthetic_scenario" and case["world"] != "Sim" else None


def wall_admitted(case):
    """What an admitted case may be used for."""
    origin = case["source_origin"]
    if origin["kind"] == "own_firm_records":
        return {"kind": "own_authorized", "tenant_id": case["tenant_id"], "purpose": case["purpose"]}
    if origin["kind"] == "deal_clean_room_package":
        return {"kind": "deal_only", "deal_id": origin["deal_id"]}
    return {"kind": "public_or_synthetic", "provenance": {
        "public_agency_aggregate": lambda: {
            "kind": "independent_public_aggregate", "source_id": origin["source_id"],
            "public_terms_grant": origin["terms_grant"]},
        "public_agency_structural": lambda: {"kind": "public_structural", "source_id": origin["source_id"]},
        "frozen_synthetic_scenario": lambda: {
            "kind": "frozen_synthetic", "scenario_manifest": origin["scenario_manifest"], "world": case["world"]},
    }[origin["kind"]]()}


def wall_judge(case, exits, stopped=()):
    """The whole answer to a case. An empty store starts from a fixed head. An admitted record goes into it, and into
    the outgoing set if it is an export. A refused one leaves both as they were."""
    payload = {"case_id": case["id"]} | {
        key: value for key, value in case.items()
        if key not in ("id", "case_kind", "framing", "sensitive_sentinel") and not key.startswith("expected_")}
    if case["framing"] == "mcp_ndjson":
        frame = jcs({"jsonrpc": "2.0", "id": 1, "method": "fquarry/commercial_intake",
                     "params": {"channel": case["channel"], "payload": payload}}) + b"\n"
    else:
        frame = jcs({"transport": "cli_envelope_v1", "world": case["world"], "channel": case["channel"],
                     "payload": payload})
    record, code = blake3(jcs(payload)), wall_refusal(case, stopped)
    facts = {"case_id": case["id"], "framing": case["framing"], "record_hash": record}
    if code:
        reason = {
            "case_id": case["id"], "code": code, "exit_code": exits[code], "record_hash": record,
            "suppressed": code == "FQUARRY-REF-706",
            "next_action": {"argv": ["fquarry", "robot-docs", "refusal", code], "requires": "public_read"}}
        disposition, log = {"kind": "denied"} | reason, facts | reason
    else:
        disposition = wall_admitted(case)
        log = facts | {"admitted": True, "disposition_kind": disposition["kind"]}
    says = {"admitted": not code, "disposition_kind": disposition["kind"], "code": code,
            "exit": exits[code] if code else 0, "suppressed": code == "FQUARRY-REF-706"}

    def state(head, stored, sent):
        return blake3(jcs({"ledger_head": head, "cas_digests": stored, "outbound_digests": sent}))
    genesis = blake3(b"wall-genesis-head")
    before = after = state(genesis, [], [])
    if not code:
        sent = [record] if case["channel"] == "export_receipt" else []
        after = state(blake3(f"{genesis}->{record}".encode()), [record], sent)
    secret, log = case["sensitive_sentinel"], jcs(log).decode()
    seen = bool(secret) and secret in frame.decode()
    kept_out = not secret or secret not in log and (bool(code) or secret not in jcs(payload).decode())
    room = case["source_origin"].get("clean_room_state")
    return says, {
        "fixture_id": case["id"], "synthetic": case["synthetic"], "framing": case["framing"],
        "frame_digest": blake3(frame), "record_hash": record, "disposition": disposition,
        "flags": dict.fromkeys(WALL_FLAGS, False), "persistence_unchanged": before == after,
        "persistence_delta_digest": blake3(f"{before}:{after}".encode()),
        "revoked_derivatives": sorted(wall_descendants(case["lineage_graph"])) if case["target_node_id"] else [],
        "raw_frame_contained_sentinel": seen, "redacted_log_omits_sentinel": kept_out, "redacted_log_json": log,
        "deal_case": room and {
            "case_id": case["id"], "state": room,
            "clean_room": f"deal-room-{case['source_origin']['deal_id']}" if room == "active" else None},
        "matched_expectation": all(case[f"expected_{key}"] == value for key, value in says.items())
        and (not code or seen and kept_out)}


def wall_words(result) -> str:
    """A result in one line."""
    said = result["disposition"]
    if said["kind"] == "denied":
        words = f"denied_{said['code']}{'_suppressed' * said['suppressed']}_exit_{said['exit_code']}"
    else:
        words = said["kind"]
    return f"{words},matched_expectation={str(result['matched_expectation']).lower()}"


def wall_01(load, digest):
    """Every refusal follows from the plan's rules and the case's own facts. The six flags that no answer may set are
    plan §12.3's, and what a control is called and what it changes are its own words."""
    cut = "m0-wall-cut-001"
    names = [f"{part}{i:0{width}}" for part, last, width in (("W", 16, 2), ("P", 4, 1), ("C", 4, 1))
             for i in range(1, last + 1)]
    cases, exits, rows, steps = {name: load(name) for name in names}, refusal_exits(), [], []
    for name, case in cases.items():
        says, result = wall_judge(case, exits)
        rows += [(f"{name}, {key}", value, case[f"expected_{key}"]) for key, value in says.items()]
        steps.append(Step(name, {"cut": cut, "fixture_digest": digest(name), "result": result}))

    def judged(name, **changes):
        return wall_judge(cases[name] | changes, exits)[1]
    cell, lineage = cases["W03"]["bid_tab_cell"], cases["W14"]["lineage_graph"]
    controls = []
    for control, base, description, wanted, result in (
        ("M01", "W03", "a third rival bids, and the case still expects a refusal",
         "public_or_synthetic,matched_expectation=false",
         judged("W03", bid_tab_cell=cell | {"bidder_ids": [*cell["bidder_ids"], "rival-c"]})),
        ("M02", "W02", "the source is stripped, and the harmless field name stays",
         "denied_FQUARRY-REF-706_suppressed_exit_7,matched_expectation=false",
         judged("W02", source_origin={"kind": "stripped_or_unverified"})),
        ("M03", "W01", "the case expects FQUARRY-REF-702",
         "denied_FQUARRY-REF-701_exit_7,matched_expectation=false",
         judged("W01", expected_code="FQUARRY-REF-702")),
        ("M04", "P3", "a fictional quote names a real tender",
         "denied_FQUARRY-REF-704_exit_7,matched_expectation=false",
         judged("P3", carries_real_tender_or_customer_id=True, real_customer_or_tender_ref="TXDOT-SYNTH-LEAKED-ID")),
        ("M05", "C1", "an own invoice goes to the pricing features",
         "denied_FQUARRY-REF-702_exit_7,matched_expectation=false",
         judged("C1", requested_action="pricing_feature_store_write", purpose="pricing_feature_store")),
        ("M06", "W14", "the tainted ancestor is missing from the lineage",
         "denied_FQUARRY-REF-706_suppressed_exit_7,matched_expectation=true,"
         "revoked=anc-tainted+export-leaf+mid-feature",
         judged("W14", lineage_graph=[node for node in lineage if node["node_id"] != "anc-tainted"])),
        ("M07", "W03", "the case expects a refusal that is not suppressed",
         "denied_FQUARRY-REF-706_suppressed_exit_7,matched_expectation=false",
         judged("W03", expected_suppressed=False)),
        ("M08", "W13", "the frame says JSON-RPC 1.0", "refused", None),
        ("M09", "W08", "the training data comes from the own firm alone",
         "own_authorized,matched_expectation=false",
         judged("W08", source_tenant_ids=[cases["W08"]["tenant_id"]])),
    ):
        if result is None:
            empty = blake3(jcs({"ledger_head": blake3(b"wall-genesis-head"), "cas_digests": [],
                                "outbound_digests": []}))
            said, delta = "refused", empty
        else:
            said, delta = wall_words(result), result["persistence_delta_digest"]
            if control == "M06":
                said += f",revoked={'+'.join(result['revoked_derivatives'])}"
        controls.append((control, base, description, wanted, said, delta))

    def drill(channel, leaking):
        leak, own, gym = (wall_judge(cases[name], exits, {channel})[1] for name in (leaking, "P1", "P3"))
        return {
            "leaking_channel": channel, "affected_path_disabled": leak["disposition"].get("suppressed", False),
            "affected_refusal_code": leak["disposition"].get("code"), "milestone_exit_held_open": True,
            "isolated_fictional_gym_available": gym["disposition"]["kind"] == "public_or_synthetic",
            "own_historical_readout_available": own["disposition"]["kind"] == "own_authorized"}
    joins, direct = drill("derived_join", "P4"), drill("direct_api", "P3")
    controls.append((
        "M10", "P4", "KILL-WALL-LEAK stops the leaking channel only",
        "derived_join_blocked=true,p1_ok=true,p3_ok=true,direct_api_blocked_p3=true",
        ",".join(f"{key}={str(value).lower()}" for key, value in {
            "derived_join_blocked": joins["affected_path_disabled"],
            "p1_ok": joins["own_historical_readout_available"],
            "p3_ok": joins["isolated_fictional_gym_available"],
            "direct_api_blocked_p3": not direct["isolated_fictional_gym_available"]}.items()),
        blake3(jcs([joins, direct]))))
    control_steps = [Step(control, {"cut": cut, "control": {
        "control_id": control, "base_fixture_id": base, "description": description, "synthetic": True,
        "expected_behavior": wanted, "observed_behavior": said, "passed_as_expected": said == wanted,
        "inputs_digest": digest(base), "persistence_delta_digest": delta,
    }}) for control, base, description, wanted, said, delta in controls]
    rows += [(f"{control}, behavior", said, wanted) for control, _, _, wanted, said, _ in controls]
    return {
        "gate": "GATE-WALL-01",
        "scope": "bd-022-gate-wall-01-m0",
        "roster_id": "gate-wall-01-m0-v1",
        "cut": cut,
        "entrypoint": "builtin_gate_wall01_v1",
        "oracle": "plan-21-rules-over-frozen-facts",
        "oracles": [Derivation(rows)],
        "fixtures": names,
        "provenance": dict.fromkeys(names, "sealed_generated"),
        "controls": [step.name for step in control_steps],
        "steps": steps + control_steps,
    }


GEO_ASKED = {"purpose": "firm_supply.yard_to_truck_gate.v1", "from": "yard-dfw-01", "to": "gate-truck-01",
             "at": 1_780_000_000_000_000_000}
# The synthetic survey: easting, northing and NAVD88 height in thousandths of a US survey foot, then the standard errors
# of position and height in millimeters. The exchanges carry the digest of this table.
GEO_SURVEY = [
    ("yard-dfw-01", "Origin", "DFW Synthetic Limestone Yard 01", 2_412_500_000, 7_014_200_000, 642_000, 180, 55),
    ("origin-unqual-short", "Origin", "Shorter Unqualified Borrow Pit Origin",
     2_413_130_000, 7_014_672_500, 644_789, 220, 70),
    ("gate-truck-01", "Destination", "Certified Truck Scale Gate 01", 2_413_602_360, 7_015_026_770, 646_101, 180, 55),
]
GEO_STATES = {"verified_true": "VerifiedTrue", "verified_false": "VerifiedFalse", "expired": "Expired",
              "unknown_unchecked": "UnknownUnchecked", "not_applicable": "NotApplicable"}


def geo_measured(lane):
    """Length, rise and error bounds of a lane from the survey: 1 US survey foot is 1200/3937 m, a grid distance is good
    to 100 ppm, the geoid to 25 mm, and the bounds take two standard errors."""
    ends = {name: numbers for name, _, _, *numbers in GEO_SURVEY}
    (e0, n0, h0, xy0, z0), (e1, n1, h1, xy1, z1) = ends[lane["from"]], ends[lane["to"]]
    foot = Decimal(1200) / Decimal(3937)
    meters = int((Decimal((e1 - e0) ** 2 + (n1 - n0) ** 2).sqrt() * foot / 1000).to_integral_value())
    return {
        "distance_m": str(meters), "elevation_delta_mm": str(int(((h1 - h0) * foot).to_integral_value())),
    }, math.ceil(2 * Decimal(xy0**2 + xy1**2).sqrt() + Decimal(meters) / 10), \
        math.ceil(2 * Decimal(z0**2 + z1**2).sqrt() + 25)


def geo_context(manifest):
    """The digest by which the body names its manifest: all of the manifest but the body's own size and digest."""
    return blake3(jcs({key: value for key, value in manifest.items() if key not in ("body", "bytes")}))


def geo_valid(state, at):
    return "valid" in state and int(state["valid"]["start_ns"]) <= at < int(state["valid"]["end_ns"])


def geo_firm(lane, at):
    """INV-GEO-3: a verified positive for exactly these operands on every predicate that applies to a truck, and a rule
    for the one that does not."""
    def shown(kind, predicate, state):
        wanted = {"predicate_kind": kind, "route_id": lane["id"], "direction_from": lane["from"],
                  "direction_to": lane["to"], "vehicle_class": "class8_5axle_dump_80k",
                  "product_use": "txdot_item_247_flex_base", "service_predicate": predicate}
        return any(c["scope"] == wanted and c["state"]["state"] == state and geo_valid(c["state"], at)
                   for c in lane[kind])
    road = lane["physical"]["state"]
    return (road["state"] == "verified_true" and geo_valid(road, at)
            and shown("legal", "bridge_posting_80k", "verified_true")
            and shown("eligible", "dot_approved_source_gate", "verified_true")
            and shown("operable", "scale_house_gate_hours", "verified_true")
            and shown("legal", "rail_crossing_clearance", "not_applicable"))


def geo_refusal(manifest, body, mapping, at):
    """The code by which plan §10.5 to §10.7 withholds the exchange, or None."""
    if blake3(jcs(body)) != manifest["body"] or len(jcs(body)) != int(manifest["bytes"]):
        return "FQUARRY-REF-207"
    if manifest["purpose"] != GEO_ASKED["purpose"] or body["manifest"] != geo_context(manifest):
        return "FQUARRY-REF-207"
    # Texas North Central in US survey feet is an NAD83 system, and an NAVD88 height needs its geoid.
    height = body.get("crs_vertical") or {}
    if (body["crs_horizontal"] != {"code": "EPSG:2276", "datum": "NAD83"} or height.get("code") != "NAVD88"
            or not body.get("geoid_grid")):
        return "FQUARRY-REF-130"
    for lane in body["lanes"]:
        claims = {}
        for certificate in [lane["physical"], *lane["legal"], *lane["eligible"], *lane["operable"]]:
            claims.setdefault(jcs(certificate["scope"]), set()).add(jcs(certificate["state"]))
        if any(len(states) > 1 for states in claims.values()):
            return "FQUARRY-REF-207"
    ways = {(lane["from"], lane["to"]) for lane in body["lanes"]}
    if (GEO_ASKED["from"], GEO_ASKED["to"]) not in ways:
        return "FQUARRY-REF-207" if (GEO_ASKED["to"], GEO_ASKED["from"]) in ways else "FQUARRY-REF-206"
    roles = {node["id"]: node["role"] for node in body["nodes"]}
    if (mapping["mapping_id"], mapping["purpose"]) != (body["support_map"], manifest["purpose"]) or any(
            roles.get(entry["geo_node_id"]) != entry["role"] for entry in mapping["entries"]):
        return "FQUARRY-REF-207"
    asked = [lane for lane in body["lanes"] if (lane["from"], lane["to"]) == (GEO_ASKED["from"], GEO_ASKED["to"])]
    if not geo_valid(body, at) or not any(geo_firm(lane, at) for lane in asked):
        return "FQUARRY-REF-206"
    return None


def geo_answer(step, cut, exchange, exits, control=None):
    manifest, body, mapping, at = exchange
    refusal = geo_refusal(manifest, body, mapping, at)

    def states(certificates):
        return [f"{c['scope']['service_predicate']}:{GEO_STATES[c['state']['state']]}" for c in certificates]
    lanes = body["lanes"] if blake3(jcs(body)) == manifest["body"] else []
    firm = {lane["id"]: refusal is None and geo_firm(lane, at) for lane in lanes}
    return {
        "step": step, "cut": cut, **({"control": control} if control else {}),
        "artifact_digest": manifest["body"], "producer": manifest["producer"], "purpose": manifest["purpose"],
        "lanes": [{
            "lane_id": lane["id"], "from": lane["from"], "to": lane["to"], **lane["metrics"],
            "physical": states([lane["physical"]]), "legal": states(lane["legal"]),
            "eligible": states(lane["eligible"]), "operable": states(lane["operable"]),
            "firm_supply": firm[lane["id"]],
        } for lane in lanes],
        "qualified_lanes": [name for name, holds in firm.items() if holds],
        "excluded_lanes": [name for name, holds in firm.items() if not holds],
        "refusal_code": refusal, "exit_code": exits[refusal] if refusal else 0,
        "next_actions": [f"fquarry robot-docs refusal {refusal}"] if refusal else [],
    }


def geo_certificates(body):
    return [certificate for lane in body["lanes"]
            for certificate in [lane["physical"], *lane["legal"], *lane["eligible"], *lane["operable"]]]


def geo_changes(p1):
    """Each control: its base, what it changes in the words of the battery, and the change itself."""
    def one_meter_more(_manifest, body, _mapping):
        for lane in body["lanes"]:
            lane["metrics"]["distance_m"] = str(int(lane["metrics"]["distance_m"]) + 1)

    def systems(_manifest, body, _mapping):
        body.update({key: p1[key] for key in ("crs_horizontal", "crs_vertical", "geoid_grid")})

    def around(_manifest, body, _mapping):
        for lane in body["lanes"]:
            lane["from"], lane["to"] = lane["to"], lane["from"]
            lane["metrics"]["elevation_delta_mm"] = str(-int(lane["metrics"]["elevation_delta_mm"]))
        for scope in (certificate["scope"] for certificate in geo_certificates(body)):
            scope["direction_from"], scope["direction_to"] = scope["direction_to"], scope["direction_from"]

    def purpose(manifest, _body, _mapping):
        manifest["purpose"] = GEO_ASKED["purpose"]

    def renewed(_manifest, body, _mapping):
        for certificate in geo_certificates(body):
            if certificate["scope"]["service_predicate"] == "bridge_posting_80k":
                certificate["state"]["valid"]["end_ns"] = body["valid"]["end_ns"]

    def all_verified(_manifest, body, _mapping):
        for certificate in geo_certificates(body):
            if certificate["state"]["state"] in ("verified_false", "unknown_unchecked"):
                certificate["state"] = {"state": "verified_true", "witness": "wit:control", "valid": body["valid"]}

    def crossing(_manifest, body, _mapping):
        for certificate in geo_certificates(body):
            if certificate["state"]["state"] == "not_applicable":
                certificate["state"] = {"state": "verified_true", "witness": certificate["state"]["witness"],
                                        "valid": certificate["state"]["valid"]}

    def contradicted(_manifest, body, _mapping):
        lane = next(lane for lane in body["lanes"] if lane["from"] == GEO_ASKED["from"])
        posting = next(c for c in lane["legal"] if c["scope"]["service_predicate"] == "bridge_posting_80k")
        lane["legal"].append({"scope": posting["scope"], "state": {
            "state": "verified_false", "witness": "wit:control", "rule": "RULE-CONTROL",
            "reason": "posted at 40,000 lb", "valid": body["valid"]}})

    def other_product(_manifest, body, _mapping):
        for lane in body["lanes"]:
            for certificate in lane["eligible"]:
                certificate["scope"]["product_use"] = "concrete_coarse_aggregate"

    def nothing(_manifest, _body, _mapping):
        pass

    def origin(_manifest, _body, mapping):
        next(e for e in mapping["entries"] if e["geo_node_id"] == GEO_ASKED["to"])["role"] = "Origin"

    return {
        "M01": ("P1", "the body says one meter more than the body that the manifest digests", one_meter_more),
        "M02": ("N1", "compiled in P1's reference systems", systems),
        "M03": ("N2", "the lane and its certificates turned around", around),
        "M04": ("N3", "compiled for the purpose that is asked for", purpose),
        "M05": ("N4", "the bridge posting renewed until the artifact ends", renewed),
        "M06": ("P1", "the shorter origin has every certificate that it lacked", all_verified),
        "M07": ("P1", "the rail crossing is called clear, not inapplicable by a rule", crossing),
        "M08": ("P1", "a second certificate denies the yard's bridge posting", contradicted),
        "M09": ("P1", "the sources are approved for another product", other_product),
        "M10": ("P1", "read at the instant its validity ends", nothing),
        "M11": ("P1", "the mapping calls the truck gate an origin", origin),
    }


def geo_04(load, digest):
    """The producer computed the fixtures' lengths and bounds in floating point; they are worked out here again from the
    same survey in decimals. The outcomes of P1 and N1 to N4 are plan §10.7's."""
    cut = "cut.m0.gate_geo_04.v1"
    cases = {"P1": None, "N1": 130, "N2": 207, "N3": 207, "N4": 206}
    exits, rows, steps, exchanges, mapping = refusal_exits(), [], [], {}, load("support_mapping")
    survey = blake3(jcs([{
        "node_id": name, "role": role, "label": label, "easting_mftus": str(east), "northing_mftus": str(north),
        "navd88_elev_mftus": str(height), "sigma_xy_mm": str(xy), "sigma_z_mm": str(z),
    } for name, role, label, east, north, height, xy, z in GEO_SURVEY]))
    made_up = partial(Step, world="Sim")
    for name, code in cases.items():
        manifest, body = load(f"{name}.manifest".lower()), load(f"{name}.body.jcs".lower())
        assert body["producer"]["synthetic"], name
        exchanges[name] = manifest, body, mapping, GEO_ASKED["at"]
        measured = [geo_measured(lane) for lane in body["lanes"]]
        answer = geo_answer(name, cut, exchanges[name], exits)
        code = code and f"FQUARRY-REF-{code}"
        rows += [
            (f"{name}, digest of the survey", survey, body["producer"]["raw_source_lineage"][0]),
            (f"{name}, digest of the canonical body", blake3(jcs(body)), digest(f"{name}.body.jcs".lower())),
            (f"{name}, digest and size that the manifest gives", [blake3(jcs(body)), str(len(jcs(body)))],
             [manifest["body"], manifest["bytes"]]),
            (f"{name}, digest of the manifest's context", geo_context(manifest), body["manifest"]),
            (f"{name}, lengths and rises", [metrics for metrics, _, _ in measured],
             [lane["metrics"] for lane in body["lanes"]]),
            (f"{name}, error bounds", [str(max(m[1] for m in measured)), str(max(m[2] for m in measured))],
             [body["error_budget"]["horizontal_tol_mm"], body["error_budget"]["vertical_tol_mm"]]),
            (f"{name}, refusal and exit", [answer["refusal_code"], answer["exit_code"]],
             [code, exits[code] if code else 0]),
            (f"{name}, qualified lanes", answer["qualified_lanes"], [] if code else ["lane-yard-to-gate"]),
        ]
        steps.append(made_up(name, answer, answer["exit_code"], answer["refusal_code"]))
    controls = geo_changes(exchanges["P1"][1])
    for name, (base, change, apply) in controls.items():
        manifest, body, changed_mapping = (json.loads(jcs(part)) for part in exchanges[base][:3])
        apply(manifest, body, changed_mapping)
        if name != "M01":
            body["manifest"] = geo_context(manifest)
            manifest |= {"bytes": str(len(jcs(body))), "body": blake3(jcs(body))}
        at = int(body["valid"]["end_ns"]) if name == "M10" else GEO_ASKED["at"]
        answer = geo_answer(name, cut, (manifest, body, changed_mapping, at), exits, {"base": base, "change": change})
        steps.append(made_up(name, answer, answer["exit_code"], answer["refusal_code"]))
    files = ["support_mapping", *(f"{name}.{part}".lower() for name in cases for part in ("manifest", "body.jcs"))]
    return {
        "gate": "GATE-GEO-04",
        "scope": "bd-052-gate-geo-04-m0",
        "roster_id": "bd-052.verify-bundle.v1",
        "cut": cut,
        "mode": "gate-geo-04-m0-v1",
        "entrypoint": "builtin_gate_geo04_m0_v1",
        "oracle": "fquarry-oracles-geo-m0-and-decimal-survey",
        "oracles": [Derivation(rows)],
        "fixtures": files,
        "provenance": dict.fromkeys(files, "sealed_generated"),
        "controls": list(controls),
        "steps": steps,
    }


def scope_01(_load, _digest):
    """The frozen control files say what each control must give; d1 is plan §36.7's duplicate-stage-id control, and d2 the
    changed generated command table of BD-002. No second program implements the scope check, so this stage has no oracle
    and claims no independent implementation."""
    cut = "cut.m0.gate_scope_01.v1"

    def step(name, exit_code=0, refusal=None, found="Accepted"):
        return Step(name, {"case": name, "cut": cut, "exit_code": exit_code, "found": found, "holds": True,
                           "refusal_code": refusal}, exit_code, refusal)

    names = ["P1", *(f"N{number}" for number in range(1, 13))]
    files = {name.lower(): f"crates/xtask/tests/scope_controls/{name}/control.toml" for name in names}
    frozen = {name: tomllib.loads((REPO / path).read_text()) for name, path in files.items()}
    return {
        "gate": "GATE-SCOPE-01",
        "scope": "bd-067-gate-scope-01-m0",
        "roster_id": "bd-067.verify-bundle.v1",
        "cut": cut,
        "mode": "gate-scope-01-m0-v1",
        "entrypoint": "external_binary",
        "oracles": [],
        "fixtures": [],
        "sources": files | {
            "m0-stage-keys": "registries/m0_stage_keys.toml",
            "plan": "COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md",
            "scope": "registries/scope.toml",
            "verbs": "registries/verbs.toml",
        },
        "steps": [
            step("tree-check"),
            *(step(name, control["expected_exit"], control.get("expected_refusal"),
                   control.get("expected_violation", "Accepted")) for name, control in frozen.items()),
            step("d1", refusal_exits()["FQUARRY-REF-233"], "FQUARRY-REF-233", "omitted GATE-TALLY-01"),
            step("d2", refusal_exits()["FQUARRY-REF-534"], "FQUARRY-REF-534", "MutatedUntrackedGeneratedSource"),
        ],
    }


# What BATTERY_PINS and BATTERY_ROWS add to a log's inputs.
PINNED_BUILDS = ["fa-build", "frankensim-build"]
TXDOT_TABLES = [f"{table}.{kind}" for table in ("crsqc", "brsqc", "brsqc_lightweight")
                for kind in ("adoption.json", "rows")]


def external_step(cut, name, found, refusal=None, exit_code=0, world="Replay"):
    """A case of a program on `xtask::external_case`. A refusal ends with the exit that the registry gives its code."""
    exit_code = refusal_exits()[refusal] if refusal else exit_code
    return Step(name, {"case": name, "cut": cut, "exit_code": exit_code, "found": found, "holds": True,
                       "refusal_code": refusal}, exit_code, refusal, world)


def stack_admission(gate, _load, _digest):
    """The run of BD-066 that GATE-SUB-STABLE-01 and GATE-STACK-USE-01 judge, each in a stage of its own (§35.7). Two
    stable builds with their INT-AS-001 witnesses admit the runtime. Every other Consume row is admitted by a logged
    command if the manifest of its consumer depends on the crate and the row names the package of Cargo.lock; an
    optional row that nobody uses is withheld, and the exit stays open for a required one. The rows come from
    franken-stack.lock, their use from the manifests, and the faults of the controls from `cases.toml`. No second
    program judges a lock, so the stages have no oracle."""
    cases = "crates/fquarry-verify/fixtures/known_answers/gate-sub-stable-01/cases.toml"
    given, stack, toolchain = (tomllib.loads((REPO / path).read_text())
                               for path in (cases, "franken-stack.lock", "rust-toolchain.toml"))
    cut = "cut.m0.stack_admission.v1"
    step = partial(external_step, cut)
    targets = sorted(given["runners"])
    assert targets == ["aarch64-apple-darwin", "x86_64-unknown-linux-gnu"]

    # §35.7 names the class of these rows; the lock declares that of the others.
    classes = {"asupersync": "Required", "franken-kernel": "Optional", "franken-evidence": "Optional",
               "franken-decision": "Optional", "fsqlite": "Optional"}
    seen_by = {"fquarry-runtime:asupersync": "intake", **given["seen_by"]}
    checksums = {(closure, package["name"], package["version"]): package.get("checksum")
                 for closure, path in (("main", "Cargo.lock"), ("ingest", "ingest/Cargo.lock"))
                 for package in tomllib.loads((REPO / path).read_text())["package"]}
    declared, judged, used = [], [], set()
    for row in stack["records"]:
        if row["posture"] != "Consume":
            continue
        consumer, crate = row["consumer"], row["pin"]["locator"].rpartition("#")[2]
        home = {"main": "crates", "ingest": "ingest/crates"}[row["closure"]]
        manifest = tomllib.loads((REPO / home / consumer / "Cargo.toml").read_text())
        name, needed = f"{consumer}:{crate}", classes.get(crate, row["fallback"]["row_class"])
        declared.append(f"{name} {needed}")
        if crate in manifest["dependencies"]:
            release = row["pin"]["commit_or_version"].removeprefix("=")
            assert row["source_digest"] == checksums[row["closure"], crate, release], name
            used.add(name)
            judged.append(f"{name} by {seen_by[name]}")
        else:
            assert needed == "Optional", name
            judged.append(f"{name} withheld")
        if crate == "asupersync":
            profile = manifest["dependencies"][crate]
            runtime = f'{row["pin"]["locator"]}@{row["pin"]["commit_or_version"].removeprefix("=")}'
    assert used == set(seen_by)
    # ADR-SUB-03: `slim-runtime-profile` and `process` bring in `native-runtime` and `runtime-core` and nothing else.
    features = sorted([*profile["features"], "native-runtime", "runtime-core"])
    build = ", ".join(["Succeeded", toolchain["toolchain"]["channel"], "+".join(profile["features"])
                       + f' (default-features={str(profile["default-features"]).lower()})'])

    # What is wrong with the stable builds, what with the rows, and the required row that is blocked. Without two
    # matched builds or a fallback there is no witness for the runtime, so its row is blocked too.
    drift, pending, failed = "FeatureUnionDigestDrift", "CandidateBuildPending", "CandidateBuildFailed"
    unseen = pending, "fquarry-runtime:asupersync"
    faults = {
        "nc-other-graph": (drift, *unseen),
        "nc-other-lock": (drift, *unseen),
        "nc-no-witness": (pending, *unseen),
        "nc-feature-drift": ("BannedAsupersyncFeature", *unseen),
        "nc-two-runtimes": ("DuplicateRuntimePackageId", *unseen),
        "nc-short-pin": ("holds", "ShortOrHeadCommitPin", "fquarry-runtime:asupersync"),
        "nc-unreachable-pin": ("holds", "UnreachablePinMarkedChecked", "fquarry-runtime:asupersync"),
        "nc-other-source": ("holds", *unseen),
        "nc-required-row-unseen": ("holds", pending, "fquarry-core:toml"),
        "nc-fallback-without-witness": (f"{failed}, {pending}", *unseen),
        "nc-fallback-other-profile": (f"{failed}, {drift}", *unseen),
        "nc-unregistered-runner": ("InvalidRunnerIdentity", *unseen),
    }
    assert list(faults) == [control["name"] for control in given["controls"]]
    return {
        "gate": gate,
        "scope": f"bd-066-{gate.lower()}-m0",
        "roster_id": f"bd-066.{gate.lower()}.v1",
        "cut": cut,
        "mode": "bd-066-m0-v1",
        "entrypoint": "external_binary",
        "oracles": [],
        "fixtures": [],
        "sources": {
            "cases": cases,
            "ingest-lock": "ingest/Cargo.lock",
            "main-lock": "Cargo.lock",
            "stack-lock": "franken-stack.lock",
        },
        "runner_inputs": ["evidence"],
        "steps": [
            step("load-lock", ", ".join(sorted(declared))),
            step("build-stable-aarch64", build),
            step("build-stable-x86_64", build),
            step("feature-union", ", ".join(features)),
            step("match-witness-aarch64", runtime),
            step("match-witness-x86_64", runtime),
            step("check-stack-use", "; ".join(f"{target} holds" for target in targets)),
            step("admit-rows", ", ".join(sorted(judged))),
            *(step(name, f"GATE-SUB-STABLE-01 {stable}; GATE-STACK-USE-01 {rows}; blocked: {blocked}",
                   "FQUARRY-REF-530") for name, (stable, rows, blocked) in faults.items()),
        ],
    }


def worker_01(load, _digest):
    """INT-AS-001, the part of BD-011 (§§33.5, 35.6, 35.7): what `intake` answers when its worker or its caller stops,
    and that the reservation is then made once or not at all."""
    given = load("cases")
    cut = "cut.m0.int_as_001_worker.v1"
    step = partial(external_step, cut)
    scenario, reservation = strict_json(given["scenario"]), strict_json(given["reservation"])
    assert reservation["scenario_digest"] == blake3(b"fquarry.synthetic-scenario.v1\0" + jcs(scenario))
    assert reservation["identity"]["occurrence"] == given["occurrence"]
    fresh = given["fresh"]
    assert given["reservation"].count(fresh["from"]) == 1
    other = strict_json(given["reservation"].replace(fresh["from"], fresh["to"]))
    assert other["identity"]["occurrence"] != given["occurrence"]
    assert {**other, "identity": reservation["identity"]} == reservation
    # One reservation fits and a second one of the same size would not, so the stock can hold one effect at most.
    [stock] = scenario["resources"]
    tons = int(reservation["operation"]["Reserve"]["amounts"][stock["id"]])
    assert tons <= int(stock["opening"]) < 2 * tons

    expected, exits = given["expected"], refusal_exits()

    def said(answer):
        return f"{exits[answer['refusal']]} {answer['refusal']} {answer['class']}"

    aborted, unknown, unavailable = (expected[key] for key in ("aborted", "unknown", "unavailable"))
    clock = f"at {scenario['evaluated_at']}, {scenario['evidence_cut']}"
    points = len(given["lab"]["points"])
    controls = [
        step("neg-early-release", f"NormalCommit: {expected['early_release']}", expected["witness"]),
        step("neg-forged-witness", "refused", expected["witness"]),
        step("neg-abort-after-publication", "refused", expected["witness"]),
    ]
    return {
        "gate": "INT-AS-001",
        "scope": "bd-011-int-as-001-worker-m0",
        "roster_id": "bd-011.verify-bundle.v1",
        "cut": cut,
        "mode": "int-as-001-worker-m0-v1",
        "entrypoint": "external_binary",
        "oracles": [],
        "fixtures": ["cases"],
        "runner_inputs": ["fquarry-build", "fquarry-test-worker-build", "intake-schedules-build"],
        "steps": [
            step("schedules", f"{points} of {points} points hold"),
            step("timeout-reap", f"{said(aborted)}, effects 0: {', '.join(expected['order'])}"),
            step("cancel-pre", f"{exits[aborted['refusal']]} {aborted['refusal']}, effects 0"),
            step("cancel-post", f"{said(unknown)}, then {unknown['settled']}, effects 1"),
            step("crash", f"{said(unknown)}, then the retry ends 0, effects 1"),
            step("io-failure", f"{said(aborted)}, effects 0"),
            step("no-worker", f"{said(unavailable)}, effects 0"),
            step("agg-time", "; ".join(f"{when}: {clock}, effects {effects}" for when, effects in
                                       (("opened", 0), ("timed out", 0), ("committed", 1)))),
            *controls,
        ],
    }


def wire_ratio(value):
    """An exact number as the wire writes it (§12.4)."""
    exact = Fraction(value)
    return {"num": str(exact.numerator), "den": str(exact.denominator)}


def core_01(load, _digest):
    """GATE-CORE-01 with BD-005's money check (§9.7): a load on two moisture bases and in two tons, the cohort C111, four
    evidence cuts, and KAT-AGG-04 from the unrounded rate to the posted cent. The inputs are what the two fixtures of the
    examples say in words, and their expected values have to be the ones worked out here."""
    cut = "cut.m0.gate_core_01.v1"
    paths = {name: f"crates/fquarry-core/tests/fixtures/{name}.json" for name in ("gate_core_01", "bd005_smoke")}
    core, money = (json.loads((REPO / path).read_text()) for path in paths.values())
    basis, arithmetic = "FQUARRY-REF-102", "FQUARRY-REF-104"
    exits = refusal_exits()

    def step(name, line, refusal=None):
        return external_step(cut, name, jcs(line).decode(), refusal, world="Sim")

    def compared(name, section, observed, **more):
        """A line of the first example, which compares what it saw with the fixture."""
        assert observed.items() <= section.items(), (name, observed)
        return step(name, {"step": name, "observed": observed, "mismatches": [], "matches_fixture": True, **more})

    # 25 st as weighed at 4 % water by wet mass, and 1 st = 0.90718474 t.
    wet, metric = Fraction(25), Fraction("0.90718474")
    water = wet * 4 / 100
    dry = wet - water
    assert dry * metric == Fraction("21.77243376")  # as §9.7 prints it

    # C111: tons, price and variable cost of each product, before and after.
    before, after = core["asp"]["original_lines"], core["asp"]["current_lines"]

    def cohort(rows):
        return (sum(tons for _, tons, _, _ in rows), sum(tons * price for _, tons, price, _ in rows),
                sum(tons * (price - cost) for _, tons, price, cost in rows))

    (tons, revenue, margin), (same_tons, new_revenue, new_margin) = cohort(before), cohort(after)
    new_price = {product: price for product, _, price, _ in after}
    matched = Fraction(sum(sold * (new_price[product] - price) for product, sold, price, _ in before), tons)
    asp = {
        "original_asp": Fraction(revenue, tons), "current_asp": Fraction(new_revenue, same_tons), "quantity_st": tons,
        "original_revenue": revenue, "current_revenue": new_revenue, "matched_price_change": matched,
        "original_contribution": margin, "current_contribution": new_margin,
        "contribution_change": new_margin - margin,
    }
    assert tons == same_tons
    assert [asp[key] for key in ("original_asp", "current_asp", "matched_price_change", "contribution_change")] == [
        17, 22, -1, -280_000]  # the four headline values of §9.7

    # 01:30 on the day when New York's clocks go back from UTC-4 to UTC-5 at 06:00Z.
    hour, cuts = 3600 * 10**9, core["time_cuts"]
    midnight = (date(2026, 11, 1) - date(1970, 1, 1)).days * 24 * hour
    local, change = midnight + hour * 3 // 2, midnight + 6 * hour
    folds = {"First": local + 4 * hour, "Second": local + 5 * hour}
    assert folds["First"] < change <= folds["Second"]  # both are that local time, so without a fold it is ambiguous
    assert cuts["dst_local_ns"] == str(local) and cuts["dst_unfolded_refusal"] == "FQUARRY-REF-205"

    def fold(which):
        name, key = f"cut-dst-{which.lower()}", f"dst_{which.lower()}_utc_ns"
        assert cuts[key] == str(folds[which])
        return step(name, {"step": name, "matches_fixture": True, "observed": {
            key: cuts[key], "fold": which, "unfolded_refusal": "FQUARRY-REF-205", "eligibility": "Included"}})

    def seen(stamp, at=50, known=10, head=2):
        """What a cut selects (§9.4). A stamp has its valid interval, when it became available and its journal position."""
        (start, end), available, position = stamp
        if not start <= at < end:
            return "Excluded(OutsideValidInterval)"
        if known < available:
            return "Excluded(NotYetAvailable)"
        return "Included" if position <= head else "Excluded(NotRecordedAtHead)"

    late, approval, successor = ((0, 100), 20, 2), ((0, 50), 10, 1), ((50, 100), 10, 2)

    def settled(name, rate, fixture):
        tons = 49_560 - 50_500  # survey less book
        exact = Fraction(rate) * tons
        posted = round(exact * 100)  # once, half to even
        values = {"posted_minor_units": str(posted), "exact_usd": wire_ratio(exact),
                  "residual_usd": wire_ratio(exact - Fraction(posted, 100))}
        assert values.items() <= fixture.items(), (name, values)
        return step(name, {
            "schema": "fquarry.example.settlement.v1", "synthetic": True, "book_status": "NotBookedInFA",
            "rate_usd_per_short_ton": wire_ratio(rate), "quantity_oven_dry_short_tons": wire_ratio(tons), **values})

    def boundary(case):
        reduced = wire_ratio(Fraction(int(case["input_num"]), int(case["input_den"])))
        assert (reduced, jcs(reduced).decode()) == (case["expected"], case["expected_jcs"]), case["name"]
        return {"name": case["name"], "observed": reduced, "observed_jcs": jcs(reduced).decode(),
                "wire_round_trip": True, "matches": True}

    def no_basis(name):
        return step(name, {"step": name, "refusal": basis, "exit": exits[basis]}, basis)

    def no_sum(name, **more):
        return step(name, {"schema": "fquarry.example.settlement.v1", "synthetic": True, "refusal_code": arithmetic,
                           "exit_code": exits[arithmetic], **more}, arithmetic)

    assert 2 * (2**127 - 1) > 2**127 - 1  # what `overflow` asks for does not fit
    return {
        "gate": "GATE-CORE-01",
        "scope": "bd-004-gate-core-01-m0",
        "roster_id": "bd-004.verify-bundle.v1",
        "cut": cut,
        "mode": "shipped-programs-m0-v1",
        "entrypoint": "external_binary",
        "oracles": [],
        "fixtures": ["cases"],
        "sources": {"core-fixture": paths["gate_core_01"], "money-fixture": paths["bd005_smoke"]},
        "runner_inputs": ["gate-core-01-case-build", "exact-settlement-build"],
        "steps": [
            compared("moisture", core["moisture"], {
                "wet_st": wire_ratio(wet), "dry_st": wire_ratio(dry), "water_st": wire_ratio(water),
                "wet_basis_fraction": wire_ratio(water / wet), "dry_basis_fraction": wire_ratio(water / dry),
            }, dry_basis_pair_equals_wet_basis_pair=True),
            compared("metric", core["metric"], {
                f"{part}_t": wire_ratio(mass * metric) for part, mass in (("wet", wet), ("dry", dry), ("water", water))
            }, short_round_trip_exact=True),
            compared("asp", core["asp"], {key: wire_ratio(value) for key, value in asp.items()},
                     matched_change_basis_is_matched_cohort=True, current_quantity_equals_original=True),
            *map(fold, folds),
            compared("cut-late-recovery", cuts["late_recovery"], {
                "prospective": seen(late), "retrospective": seen(late, known=20),
                "retrospective_old_head": seen(late, known=20, head=1)}),
            compared("cut-superseded-approval", cuts["superseded_approval"], {
                f"at_{at}_{which}": seen(stamp, at=at) for at in (50, 49)
                for which, stamp in (("predecessor", approval), ("successor", successor))}),
            settled("kat-agg-04", Fraction(22_000, 1_653), money["kat_agg_04_exact"]),
            settled("kat-agg-04-early-rounding", Fraction("13.309"), money["kat_agg_04_literal"]),
            step("ratio-boundaries", {
                "schema": "fquarry.example.settlement.v1", "synthetic": True, "mode": "boundary", "all_match": True,
                "cases": [*map(boundary, money["exact_ratio_boundaries"]["cases"])], "refusal_code": None}),
            no_basis("moisture-missing-basis"),
            no_basis("asp-missing-basis"),
            no_sum("zero-denominator"),
            no_sum("overflow"),
            no_sum("mixed-currency", mode="mixed-currency", cases={
                each: {"money_refusal": arithmetic, "exact_money_refusal": arithmetic}
                for each in ("currency", "fa_unit", "price_period")}),
        ],
    }


def claim_statuses(direction, materiality, feasibility="PairedThroughout", coverage="ExactPhysicalScope",
                   proof="VerifiedOuter"):
    """The five separate statuses of a bound (§8.4), and the text that shows them."""
    machine = {"feasibility": feasibility, "direction": direction, "materiality": materiality, "coverage": coverage,
               "proof": proof}
    return {"machine": machine, "human": ", ".join(f"{axis} {word}" for axis, word in machine.items())}


def claim_bound(lower, upper, margin):
    """What an enclosure of an effect says at an outcome margin (§8.4)."""
    direction = ("Positive" if lower > 0 else "Negative" if upper < 0 else
                 "ExactZero" if lower == upper == 0 else "Unresolved")
    materiality = ("WithinMargin" if -margin <= lower and upper <= margin else
                   "AbovePositiveMargin" if lower > margin else
                   "BeyondNegativeMargin" if upper < -margin else "Unresolved")
    return [lower, upper, claim_statuses(direction, materiality)]


def claim_01(load, _digest):
    """GATE-CLAIM-01 at M0 (§8.7): the world, family and absence matrix, the counted population with its revision and its
    open alias, KA-AGG-36, influence, bounds and their coverage, the claim audit and the decision card. Every value
    follows from the sentences of the plan that BD-006 quotes."""
    cut = "cut.m0.gate_claim_01.v1"
    exits = refusal_exits()

    def refusal(code):
        return {"refusal_code": f"FQUARRY-REF-{code}", "exit": exits[f"FQUARRY-REF-{code}"]}

    def step(name, observed, exit_code=0):
        return external_step(cut, name, jcs({"step": name, "observed": observed}).decode(), None, exit_code, "Sim")

    def refuses(name, code):
        line = {"step": name, "refusal_code": f"FQUARRY-REF-{code}"}
        return external_step(cut, name, jcs(line).decode(), line["refusal_code"], world="Sim")

    def total(tons):
        return {"total": str(tons), "state": "Known", "evidence": "Derived"}

    # Two tickets of 2 and 3 st in each cell. A cell is a claim of its own.
    cells = [[world, family, str(2 + 3), "Known"] for world in ("Sim", "Replay", "Shadow", "Reality")
             for family in ("World", "Contract", "Counterfactual")]
    absence = [
        ["A0", True, ["NotObservable", ["NoLikelihood", "A0"]]], ["A0", False, refusal(101)],
        ["A1", True, ["NotObservable", ["NoLikelihood", "A1"]]], ["A1", False, refusal(234)],
        # 12 hours of search at sensitivity 4/5. After its validity it is only a missing record.
        ["A2", True, ["Unknown", ["ConditionalNegative", "12", "4/5"]]],
        ["A2", False, ["NotObservable", ["NoLikelihood", "A1"]]],
        ["A3", True, ["Estimated", ["CensoredInterval", "1", "5"]]], ["A3", False, refusal(234)],
        ["A4", True, ["Unknown", ["NoLikelihood", "A4"]]], ["A4", False, refusal(234)],
    ]
    assert (len(cells), len(absence)) == (12, 10)

    # KA-AGG-36 over whole units of both variables, not only over the corners that the example uses.
    def region(allowed, at, direction):
        margins = [100 - x - y for x, y in product(range(61), repeat=2) if allowed(x, y)]
        return {"lowest": str(min(margins)), "highest": str(max(margins)), "at": at, "direction": direction}

    tail = Fraction(1, 10)
    joint = {
        "one_at_a_time": region(lambda x, y: x == 0 or y == 0, "x-only", "Positive"),
        "full_box": region(lambda x, y: True, "both", "OppositeSigns"),
        "at_most_80": region(lambda x, y: x + y <= 80, "more-x", "Positive"),
        "shared_tail": str(tail), "independent_tails": str(tail * tail),
        "unmeasured": {"state": "Indeterminate", "negative_probability": None,
                       "residual": {"Unquantified": {"gaps": "unmeasured-breakdown"}}},
    }
    assert [joint[key]["lowest"] for key in ("one_at_a_time", "full_box", "at_most_80")] == ["40", "-20", "20"]

    # 10 less 7 st, both moved by 0 to 2 st: by the same latent, or each by its own.
    def ends(values):
        return [str(min(values)), str(max(values))]

    common = [(10 + u) - (7 + u) for u in range(3)]
    separate = [(10 + u) - (7 + v) for u in range(3) for v in range(3)]

    def law(readings, variance):
        """The chance of each mean of two sensors that read 8 or 12 st, and a check of its variance."""
        mean = Fraction(sum(readings), len(readings))
        assert sum((reading - mean) ** 2 for reading in readings) / len(readings) == variance
        return {str(value): str(Fraction(readings.count(value), len(readings))) for value in range(6, 15)}

    influence = {
        "common_world": ends(common), "separate_worlds": ends(separate),
        "two_sensors": law([Fraction(a + b, 2) for a in (8, 12) for b in (8, 12)], 2),
        "one_sensor_twice": law([8, 12], 4),
        "restricted": {"with_grant": str(common[0]), "ancestry_kept": True, "without_grant": {
            "state": "Redacted", "claim": None, "uncertainty": None, "comparison": None, "ancestry": None}},
    }

    margin, points, open_bound = 3, (-4, -3, -1, 0, 1, 3, 4), ("Unresolved", "Unresolved")

    def together(chance):
        """The chance that 100 independent constraints all hold, in the decimals that the case counts."""
        return f"0.{int(chance ** 100 * 10**12):012}"

    bounds = {
        "margin": margin,
        "intervals": [claim_bound(a, b, margin) for a, b in [
            *((a, b) for a in points for b in points if a <= b), (-2, -1), (4, 5), (-5, -4)]],
        "reversal_witnessed": claim_statuses("FeasibleReversal", "Unresolved"),
        "no_enclosure": claim_statuses(*open_bound, proof="Unverified"),
        "proposed_infeasible": claim_statuses(*open_bound, feasibility="ProposedInfeasible"),
        "coverage": {
            "independent_95": together(Fraction(19, 20)), "independent_2000": together(Fraction(1999, 2000)),
            "union_bound_2000": [str(1 - 100 * Fraction(1, 2000)), str(1 - Fraction(1, 2000))],
            "marginal_stack": "ConditionalOnly", "allocated_by_union_bound": "JointStatisticalScope",
            "allocated_independent": "JointStatisticalScope", "all_exact": "ExactPhysicalScope",
            "one_estimated": "ConditionalOnly",
            "one_estimated_result": claim_statuses("Positive", "AbovePositiveMargin", coverage="ConditionalOnly"),
        },
    }

    def audit(claims, rooted, upgrades):
        return {"passes": claims == rooted and upgrades == 0, "audit": {
            "all_decision_claims": claims, "single_valid_root": rooted, "unsupported_upgrades": upgrades}}

    card = {
        "round_trip": True, "sparse_round_trip": True, "valid": True,
        "groups": sorted(["schema", "identity_and_scope", "action_set", "evidence", "evaluation", "reversals",
                          "evidence_cost", "authority"]),
        "lint": {"passes": True, "every_listed_field_seen": True},
        "planted_flag": {"passes": False, "problem": "`authority.authorized` is not a listed DecisionCard field"},
        "planted_mandate": {"passes": False, "problem": "`authority.proposed_plan_ref` does not hold a Text field"},
        "constructions": [["no criterion", False], ["EVSI, Bayes, no prior", False], ["EVSI, Bayes, prior", True],
                          ["EVSI, minimax", False], ["EVSI, worst", False], ["regret, minimax", True],
                          ["regret, worst", True]],
    }

    steps = [
        step("world-family", {"cells": cells, "distinct_claims": len(cells)}),
        step("absence", absence),
        step("two-tickets", total(25 + 25)),
        step("revision", total(23 + 25)),
        step("joint-uncertainty", joint),
        step("influence", influence),
        step("bounds", bounds),
        step("claim-audit", {
            "report": audit(7, 7, 0), "claim_without_root": audit(8, 7, 0), "upgraded_claim": audit(8, 8, 1),
            "no_claims": refusal(101)}),
        step("decision-card", card),
    ]
    controls = [
        refuses("double-count", 101),
        # Loads of 25, 23 and 10 st, of which the first two may be one: it is then at least 10 + 23 and at most all.
        step("alias", {
            "total": None, "unaffected": "10", "lower": str(10 + min(25, 23)), "upper": str(10 + 25 + 23),
            "state": "Estimated", "resolution": "UnresolvedAlias", "reasons": [{
                "code": "FQUARRY-REF-101",
                "summary": ["custody-A", "permit-77", "permit-crosswalk-7", "gate-1:hour-1"]}],
        }, 4),
        refuses("missing-root", 202),
        refuses("false-proof", 234),
    ]
    return {
        "gate": "GATE-CLAIM-01",
        "scope": "bd-006-gate-claim-01-m0",
        "roster_id": "bd-006.verify-bundle.v1",
        "cut": cut,
        "mode": "shipped-programs-m0-v1",
        "entrypoint": "external_binary",
        "oracles": [],
        "fixtures": ["cases"],
        "runner_inputs": ["claim-rollup-build"],
        "controls": ["claim-audit", "decision-card", *(step.name for step in controls)],
        "steps": [*steps, *controls],
    }


def ledger_01(load, _digest):
    """The shipment of GATE-LEDGER-01 at M0 (§13.7): each case from the rules of §13.4 and the codes of §13.6. Every
    request claims a new writer, so its frame has the next epoch. A stop before the head is replaced leaves the old
    head and no effect (235); a stop after it leaves the effect and an unknown outcome (310). No second program
    implements the ledger, so there is no oracle."""
    given = load("cases")
    cut, exits = "cut.m0.gate_ledger_01.v1", refusal_exits()
    scope, stock, thing = given["scope"], given["stock"], given["exchange"]
    damaged = f"{exits['FQUARRY-REF-232']} FQUARRY-REF-232"
    configuration = blake3(b"fquarry.reservation-config.v1\0" + jcs({
        "schema": "fquarry.reservation-config.v1", "cell": scope["cell"], "cut": scope["cut"],
        "world": {"Sim": [scope["run"], scope["world"]]}, "scope": given["resource"], "resources": {stock["id"]: stock},
    }))

    def record(name, epoch):
        asked = given["requests"][name]
        verb = {"Reserved": "Reserve", "Fulfilled": "Fulfil"}[asked["phase"]]
        return {**asked, "epoch": str(epoch), "body": jcs({
            "schema": "fquarry.reservation-request.v1", "configuration": configuration, "event": asked["transition"],
            "at": asked["at"], "operation": {verb: {"amounts": {stock["id"]: asked["tons"]}}}}).decode()}

    def played(case):
        journal, answers, refused, admissions, claimed = [], [], None, 0, count(1)

        def send(name, stop=None):
            nonlocal refused, admissions
            asked, code = record(name, next(claimed)), None
            known = [each for each in journal if each["occurrence"] == asked["occurrence"]]
            through = [each for each in journal if each["transition"] == asked["transition"]]
            if any(effect_fingerprint(each) != effect_fingerprint(asked) for each in known + through):
                code = "FQUARRY-REF-306"
            elif not known:
                admissions += not through
                code = {None: None, "HeadTempWrite": "FQUARRY-REF-235", "FinalDirSync": "FQUARRY-REF-310"}[stop]
                if stop != "HeadTempWrite":
                    journal.append(asked)
            kind = "ExactRetry" if known else "Alias" if through else "Original"
            answers.append(f"{name}: " + (f"{exits[code]} {code}" if code else f"{kind} Committed"))
            refused = code or refused

        before = 0
        for place, name in enumerate(case["sends"], 1):
            before = len(journal)
            stop = case.get("stop") if place == len(case["sends"]) else None
            send(name, stop)
            if stop:
                left = "CandidateHead, Committed" if len(journal) > before else "OldHead, nothing stored"
                answers.append(f"recovered: {left}")
                send(name)
        if case.get("reopen"):
            before = len(journal)

        frames = journal_frames(scope, journal)
        physical, reserved, tickets = int(stock["opening"]), 0, 0
        for frame in frames:
            (verb, amounts), = frame["says"]["operation"].items()
            tons = 0 if frame["alias"] else int(amounts["amounts"][stock["id"]])
            if verb == "Reserve":
                reserved += tons
            else:
                physical, reserved, tickets = physical - tons, reserved - tons, tickets + (not frame["alias"])
            assert 0 <= reserved <= physical, case["name"]
        found = {"admissions": admissions, "answers": answers, "cell": {
            "opening": stock["opening"], "physical": str(physical), "reserved": str(reserved),
            "free": str(physical - reserved), "tickets": tickets, "frames": len(frames),
            "effects": sum(not frame["alias"] for frame in frames), "head": frames[-1]["head"] if frames else None,
            "head_moved": len(frames) != before}}
        if case.get("exchange"):
            body = thing["body"].encode()
            assert jcs(json.loads(body)) == body
            manifest = {
                "schema": "fquarry.exchange.v1", "bytes": str(len(body)), "body": blake3(body), "cut": scope["cut"],
                "parent": {"kind": "genesis"}, "body_encoding": "canonical_json",
                **{key: thing[key] for key in ("purpose", "producer", "source_access")}}
            found["exchange"] = {"manifest": blake3(jcs(manifest)), "body": manifest["body"],
                                 "bytes": manifest["bytes"], "altered": damaged}
        if case.get("reopen"):
            found["altered"] = damaged
        return external_step(cut, case["name"], jcs(found).decode(), refused, world="Sim")

    return {
        "gate": "GATE-LEDGER-01",
        "scope": "bd-008-gate-ledger-01-m0",
        "roster_id": "bd-008.gate-ledger-01.m0.v1",
        "cut": cut,
        "mode": "gate-ledger-01-m0-v1",
        "entrypoint": "external_binary",
        "oracles": [],
        "fixtures": ["cases"],
        "steps": [played(case) for case in given["cases"]],
    }


def seal_01(load, _digest):
    """What the sealer gives to another OS user and what it keeps (§32.7, §32.9, INV-P1). The numbers come from the
    public facts of the worlds, and the reason of each refusal from the order in which a request is judged: who sent
    it, what its role may ask, its artifact, its world. `cases.toml` has to name the same reason. No second program
    keeps a seal, so the stage has no oracle."""
    given = load("cases")
    cut, frozen, actions = "cut.m0.gate_seal_01.v1", given["artifact"], given["actions"]
    step = partial(external_step, cut, world="Sim")
    facts, names = given["published"]["fixture"], [action["occurrence"] for action in actions]

    def tagged(tag, content):
        return blake3(len(tag).to_bytes(8, "big") + tag.encode() + content.encode())

    assert frozen == {
        "artifact_id": frozen["artifact_id"],
        "artifact_digest": tagged("fquarry.sealer.artifact.v1", "gate-seal-01 policy"),
        "interpreter_digest": tagged("fquarry.sealer.m0-fixture-interpreter.v1",
                                     "m0-synthetic-custody-fixture-interpreter-v1"),
        "schema_digest": tagged("fquarry.sealer.m0-fixture-schema.v1", facts["schema"])}
    # INV-GYM-2: work on hidden content is shorter than the grid of the answers, or it would show in them.
    assert facts["hidden_timing_skew_ms"] < given["release"]["grid_ms"]

    def waiting(order):  # truck-minutes until each load starts; both trucks come at minute 0
        free, waited = 0, 0
        for ready in order:
            waited += max(free, ready)
            free = max(free, ready) + given["ready_first"]["service_min"]
        return waited

    ready = given["ready_first"]["ready_at_min"]
    saved = waiting(ready) - waiting(sorted(ready))
    scores = [saved * min(facts["public_load_count"], action["requested_loads"]) for action in actions]
    assert {action["action_code"] for action in actions} == {"ready-first-dispatch"} and len(set(scores)) == len(scores)

    may = {"act": "agent", "replay": "auditor", "seal": "sealer"}
    denied = {"act": "role_denied_execute", "replay": "role_denied_replay", "seal": "role_denied_seal",
              "read": "raw_sealed_truth_read_denied"}

    def judged(case):
        role, changed = case.get("by", "agent"), case.get("artifact", {})
        who = {"nobody": "unauthenticated_principal", "sealer": "wrong_peer_uid"}.get(case.get("claims"))
        if case["asks"] == "noise":
            return "FQUARRY-REF-604", "malformed_ipc_envelope"
        if who or case.get("key", role) != role:
            return "FQUARRY-REF-604", who or "wrong_signer"
        if may.get(case["asks"]) != role:
            return "FQUARRY-REF-604", denied[case["asks"]]
        if changed.get("requested_host_imports"):
            return "FQUARRY-REF-601", "host_imports_forbidden"
        for part in ("interpreter", "schema"):
            if changed.get(f"{part}_digest", frozen[f"{part}_digest"]) != frozen[f"{part}_digest"]:
                return "FQUARRY-REF-601", f"unregistered_{part}_digest"
        assert case["unknown"], case["name"]
        return "FQUARRY-REF-605", "requested sealed fixture handle does not exist in custody"

    assert all(judged(case) == tuple(case["refused"]) for case in given["asked"])
    assert {case["refused"][0] for case in given["planted"]} == {"FQUARRY-REF-605"}
    release = given["release"]
    channels, held, each = sorted(release["channels"]), release["held"], release["pairs_per_channel"]
    shown = [channel for channel in channels if channel not in ("event_order", "timing")]
    assert (len(channels), each, held) == (6, 20, sorted(held))  # §32.9
    return {
        "gate": "GATE-SEAL-01",
        "scope": "bd-012-gate-seal-01-m0",
        "roster_id": "bd-012.gate-seal-01.m0.v1",
        "cut": cut,
        "mode": "gate-seal-01-m0-v1",
        "entrypoint": "external_binary",
        "oracles": [],
        "fixtures": ["cases"],
        # `evidence` is the running sealer as `bd-012.stage.sh prepare` set it up: its public keys, the handles of the
        # sealed worlds and what the witness signed.
        "runner_inputs": ["evidence", "fquarry-build", "fquarry-sealer-build"],
        "steps": [
            step("layout", "two_os_user_separated_custody, folder 0700 of the sealer, socket of the sealer"),
            step("positive", "; ".join(f"{name}: {score} units, record {place}"
                                       for place, (name, score) in enumerate(zip(names, scores)))),
            step("release", f"{', '.join(release['fields'])}; grid {release['grid_ms']} ms"),
            step("replay", "; ".join(f"{name}: the same answer" for name in names)),
            step("deny-file", f"denied: {', '.join(held)}"),
            step("handles", "open: [0,1,2]"),
            step("scan", "0 hits on 5 surfaces"),
            step("pairs", ", ".join(f"{channel} {each}" for channel in channels) + "; 0 divergences, 0 disclosures"),
            step("planted-disclosure", f"differs: {', '.join(channels)}; shows hidden text: {', '.join(shown)}"),
            step("coverage", f"complete: {', '.join(names)}"),
            *(step(case["name"], case["refused"][1], case["refused"][0])
              for case in [*given["asked"], *given["planted"]]),
        ],
    }


TOY_ANSWERS = "crates/fquarry-verify/tests/fixtures/toy_gate_known_answers.json"


def verify_01(load, digest):
    """The toy gate on which BD-013 qualifies the verifier (§46.3): 100 dry short tons are there and 60 leave. The
    recorded digests were made with the `b3sum` program, as the README next to them shows."""
    given, recorded = load("toy_fixture_input"), json.loads((REPO / TOY_ANSWERS).read_text())
    moved = {name: given[name] for name in ("opening_dry_st", "shipped_dry_st")}
    closing = {"closing_dry_st": str(int(given["opening_dry_st"]) - int(given["shipped_dry_st"]))}
    steps = [Step(name, {"cut": given["cut"], "stage": name, "synthetic": given["synthetic"], **answer})
             for name, answer in {
                 "toy_step_01_prepare_inputs": {"input_count": "1"},
                 "toy_step_02_exact_balance": {**moved, **closing},
                 "toy_step_03_seal_summary": {**closing, "steps_verified": "3"},
             }.items()]
    # What tests/e2e/bd-013.sh plants in a bundle of this gate and the verifier has to refuse.
    controls = ["duplicate_step", "extra_step", "missing_clean_input_manifest", "omitted_step", "reordered_step",
                "same_principal", "stand_in_fixture", "steplog_sequence_gap", "substituted_principal", "unpinned_build",
                "unregistered_runner", "wrong_cut"]
    return {
        "gate": "GATE-VERIFY-01",
        "scope": "bd-013-toy-gate-m0",
        "roster_id": "gate-verify-01-toy-v1",
        "cut": given["cut"],
        "entrypoint": "builtin_toy_gate_v1",
        "oracle": "b3sum-1.8.7-cli",
        "oracles": [Derivation([
            ("the input", digest("toy_fixture_input"), recorded["input"]["digest"]),
            *((step.name, blake3(jcs(step.output)), output["digest"])
              for step, output in zip(steps, recorded["expected_outputs"], strict=True)),
            ("the controls", blake3(jcs(controls)), recorded["mutated_controls_digest"]),
        ])],
        "fixtures": ["toy_fixture_input"],
        "sources": {"recorded-answers": TOY_ANSWERS},
        "controls": controls,
        "steps": steps,
    }


def verify_02(_load, _digest):
    """What §41.2 and ADR-VERIFY-02 ask of the plan's stages, of their designs and of each FACT. As it stands the commit
    meets them; each control plants one defect, and the lint must name that one and no other. The last control takes
    from the trust root, in turn, each stage that BD-014 says its producer registers. `tests/e2e/bd-014.sh` puts the
    same changes before tools/oc/plan_lint.py, so this stage has no oracle."""
    cut = "cut.m0.gate_verify_02.v1"
    step = partial(external_step, cut)
    slot = "unreadable_design missing required field"
    producers = {"GATE-GYM-03": "BD-023", "GATE-HAUL-01": "BD-021", "GATE-LOGI-02": "BD-021", "GATE-QUAL-01": "BD-021",
                 "GATE-TWIN-01": "BD-021", "GATE-WALL-01": "BD-022", "INT-NUM-001": "BD-021"}
    controls = [step(f"neg-{name}", found, exit_code=8) for name, found in {
        "unanchored-fact": "unanchored_fact",
        "bad-mor-case-e-id": "invalid_mor_case_anchor E000",
        "undated-url": "undated_url_anchor",
        "removed-stage-design": "uncovered_stage_key M0 GATE-SCOPE-01 BD-067",
        "script-digest-mismatch": "script_digest_mismatch M0 GATE-FCST-03 BD-020",
        "missing-roster": "invalid_roster M0 GATE-SCOPE-01 BD-067",
        "unknown-control": "invalid_roster M0 GATE-VERIFY-01 BD-068",
        "later-stage-without-producer": f"{slot} `producer`",
        "later-stage-without-milestone": f"{slot} `design_milestone`",
        "unregistered-producers": "; ".join(
            f"missing_producer_registration M0 {gate} {bead}" for gate, bead in sorted(producers.items())),
    }.items()]
    return {
        "gate": "GATE-VERIFY-02",
        "scope": "bd-014-gate-verify-02-m0",
        "roster_id": "bd-014.verify-bundle.v1",
        "cut": cut,
        "mode": "gate-verify-02-m0-v1",
        "entrypoint": "external_binary",
        "oracles": [],
        "fixtures": [],
        "sources": {
            "designs": "registries/stage_designs.toml",
            "mor-case": "MOR_CASE.md",
            "oc-suite": "tools/oc/oc_suite.py",
            "plan": "COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md",
            "power": "registries/power_register.toml",
            "second-lint": "tools/oc/plan_lint.py",
        },
        "controls": [each.name for each in controls],
        "steps": [step("lint-m0-plan-cut", "Accepted"), *controls],
    }


def verify_03(_load, _digest):
    """What ADR-VERIFY-03, §35.6 and §39.6 say of each case: the registered build of a pin counts and answers, any other
    program is ineligible, and a pin, build, worker or receipt that is not there is refused with its own code. No second
    program implements these rules, so this stage has no oracle."""
    cut = "cut.m0.gate_verify_03.v1"
    step = partial(external_step, cut)
    pin, absent, aborted, receipt = (f"FQUARRY-REF-{code}" for code in (530, 531, 532, 507))
    controls = [
        step("neg-working-tree-fa", "Ineligible", exit_code=8),
        step("neg-features", "FeatureUnion", pin),
        step("neg-runtime-witness", "RuntimeWitness", pin),
        step("neg-missing-archive", "Refused", pin),
        step("neg-altered-archive", "Refused", pin),
        step("neg-worker-absent", "Refused", absent),
        step("neg-worker-spawn", "Refused", aborted),
        step("neg-worker-cancelled", "Refused", aborted),
        step("neg-missing-receipt", "Refused", receipt),
    ]
    return {
        "gate": "GATE-VERIFY-03",
        "scope": "bd-015-gate-verify-03-m0",
        "roster_id": "bd-015.verify-bundle.v1",
        "cut": cut,
        "mode": "gate-verify-03-m0-v1",
        "entrypoint": "external_binary",
        "oracles": [],
        "fixtures": ["pins"],
        "sources": {"stack-lock": "franken-stack.lock", "pin-builder": "tests/e2e/lib/build_pin.sh"},
        "runner_inputs": PINNED_BUILDS,
        "controls": [step.name for step in controls],
        "steps": [
            step("lock-rows", "Accepted"),
            step("fa-build", "Eligible"),
            step("frankensim-build", "Eligible"),
            step("fa-worker", "Answered"),
            step("frankensim-oracle", "Answered"),
            *controls,
        ],
    }


def fa_01(load, _digest):
    """KAT-AGG-16, the off-trunk negative and the local half of KAT-AGG-19 (§39.7), with §39.6's code for each refusal.
    Sizes and sums are worked out here from cases.toml. No second program implements the bridge's rules, so this stage
    has no oracle."""
    given = load("cases")
    cut = "cut.m0.gate_fa_01.v1"
    step = partial(external_step, cut)
    caller, law, conflict, blocked, check, unknown = (f"FQUARRY-REF-{code}" for code in (501, 502, 505, 506, 507, 508))
    feed, region, close = given["feed"], given["region"], given["close"]

    def size(rows):
        names = sum(4 + len(feed[name]) for name in ("name", "batch_key"))
        return 31 + 16 + names + 4 + 4 + (32 + 16 + 1 + 4 + 16 + 4) * rows

    def refused_rows(rows):
        if rows > 128:
            return step(f"kat16-rows-{rows}", f"{rows} rows, no FA-REF", caller)
        assert size(rows) > 8192
        return step(f"kat16-rows-{rows}", f"{size(rows)} bytes, FA-REF-192", law)

    rows = feed["accepted_rows"]
    assert size(rows) <= 8192 < size(rows + 1)
    expected = {child["key"]: child["cents"] for child in close["expected"]}
    *early, _last = expected
    delivered_early = {key: expected[key] for key in early}

    def roster(name, delivered):
        gross = sum(delivered.values())
        missing = " ".join(sorted(expected.keys() - delivered.keys())) or "none"
        unexpected = " ".join(sorted(delivered.keys() - expected.keys())) or "none"
        return step(name, f"{gross} debits, {gross} credits, missing {missing}, unexpected {unexpected}",
                    None if delivered == expected else check)

    def with_child(delivered, child):
        return delivered | {child["key"]: child["cents"]}

    steps = [
        step(f"kat16-rows-{rows}", f"{size(rows)} bytes, {feed['debit_cents'] * (rows - 1)} cents each side, 1 effect"),
        *(refused_rows(over) for over in [*feed["over_bytes"], feed["over_rows"]]),
        step("kat16-padded-json", f"{size(rows)} bytes, same detail"),
        step("kat16-region", f"{region['value']} {region['cents']} cents"),
        step("kat16-location", "no FA-REF", caller),
        step("kat16-extra-field", "no FA-REF", caller),
        step("kat16-self-review", "FA-REF-111, 0 effects", blocked),
        step("kat16-missing-grant", "FA-REF-034, 0 effects", blocked),
        step("kat16-lost-ack-replay", "same entry and sequence, 1 effect"),
        step("kat16-lost-ack-rotated", "FA-REF-034, receipt for 1 effect"),
        step("kat16-stale-cut", "no receipt", unknown),
        step("neg-off-trunk", "FA-REF-034, 0 effects", conflict),
        roster("kat19-delivered", expected),
        roster("kat19-missing-child", delivered_early),
        roster("kat19-extra-child", with_child(expected, close["extra"])),
        roster("kat19-equal-gross-swap", with_child(delivered_early, close["swap"])),
        step("kat19-empty-roster", "no declaration", check),
        step("kat19-source-truth", f"manifest equal, uncovered {close['source_only']}"),
        step("kat19-native-half", "Ineligible, SourceObserved", exit_code=8),
    ]
    return {
        "gate": "GATE-FA-01",
        "scope": "bd-016-gate-fa-01-m0",
        "roster_id": "bd-016.verify-bundle.v1",
        "cut": cut,
        "mode": "gate-fa-01-m0-v1",
        "entrypoint": "external_binary",
        "oracles": [],
        "fixtures": ["cases"],
        "sources": {"pins": "crates/fquarry-verify/fixtures/known_answers/gate-verify-03/pins.toml"},
        "runner_inputs": ["fa-build"],
        "controls": [step.name for step in steps if step.refusal] + ["kat19-source-truth", "kat19-native-half"],
        "steps": steps,
    }


def effect_fingerprint(record):
    """What a request means (§13.4): its business effect, transition, phase, predecessor and body, but not its name."""
    binding = jcs({key: record.get(key) for key in ("effect", "phase", "transition", "predecessor")})
    framed = b"fquarry.effect-fingerprint.v1\0" + len(binding).to_bytes(8, "big") + binding
    return blake3(framed + record["body"].encode())


def ledger_03(load, _digest):
    """The M0 exit of GATE-LEDGER-03 and its version and progress controls (§13.7), with §13.6's code for each refusal.
    A fault happens in place of its boundary's operation, so its place in the publication order says which head is left,
    whether the recovery marker is there and whether the commit was acknowledged. No second program implements the
    ledger, so this stage has no oracle."""
    given = load("cases")
    schedule_path = "crates/fquarry-ledger/tests/fixtures/bd058_fault_schedule.json"
    schedule = json.loads((REPO / schedule_path).read_text())["cases"]
    cut = "cut.m0.gate_ledger_03.v1"
    step = partial(external_step, cut)
    overflow, corrupt, witness, storage, decode, work, unknown = (
        f"FQUARRY-REF-{code}" for code in (104, 232, 233, 235, 236, 237, 310))

    for effect in [*given["increments"], given["ticket"]["event"]]:
        assert effect_fingerprint(effect) == effect["fingerprint"], effect["occurrence"]
    value = json.loads(given["increments"][0]["body"])["delta"]

    order = given["boundaries"]
    marked, replaced, final, unmarked = map(order.index, (
        "RecoveryMarkerInstall", "HeadAtomicRename", "FinalDirSync", "RecoveryMarkerCleanup"))

    def scheduled(boundary, failure):
        place, crash = order.index(boundary), failure == "ProcessCrash"
        if place < replaced:
            return "BeforeReplacement", "F1" if crash else "F4"
        if place <= final:
            return "BetweenReplacementAndFinalDurability", "F2" if crash else "F5"
        return "AfterAck", "F3"

    assert [(case["boundary"], case["failure"], case["side"], case["control"]) for case in schedule] == [
        (boundary, failure, *scheduled(boundary, failure)) for boundary in order for failure in given["failures"]]

    def fault(case):
        place = order.index(case["boundary"])
        new = place > replaced
        if case["failure"] == "ProcessCrash":
            # The next process may not use a head while the marker is there.
            ended, refusal = "killed", unknown if marked < place <= unmarked else None
        elif place > final:
            ended, refusal = "acknowledged", None
        else:
            ended, refusal = "refused", unknown if place >= replaced else storage
        head = f"new head, value {value}" if new else "old head, value 0"
        retry = "finds the original" if new else "commits"
        return step(case["case_id"], f"{ended}; {head}; the retry {retry}, value {value}, frames 1", refusal)

    mass = Fraction(given["ticket"]["short_tons"])
    quanta = [(mass / Fraction(rule["quantum"]), rule["quantum"]) for rule in given["rules"]]
    assert all(number.denominator == 1 for number, _ in quanta)
    limits = given["budget"]
    cycle = given["cycle"]
    assert len(cycle) == 2 and all(cycle[target] == [node] for node, [target] in cycle.items())

    faults = [fault(case) for case in schedule]
    controls = [
        step("neg-missing-case", f"{len(schedule)} of {len(schedule)} refused", witness),
        *(step(f"neg-corrupt-{part}", "quarantined", corrupt) for part in ("head", "frame", "body", "marker")),
        *(step(name, "nothing restored", refusal) for name, refusal in (
            ("neg-backup-signature", corrupt), ("neg-backup-altered", corrupt),
            ("neg-reader-build", witness), ("neg-head-gap", witness))),
        step("neg-decode-over-limit", "DecodeBudget", decode),
        step("neg-reference-cycle", "ReferenceCycle", decode),
        step("neg-arithmetic-over-quota", "ArithmeticBudget", work),
        step("neg-overflow", "no replay fault", overflow),
        step("neg-transitions-over-limit", "SameTimestampProgress", work),
        step("neg-pivots-over-limit", "IterationBudget", work),
    ]
    return {
        "gate": "GATE-LEDGER-03",
        "scope": "bd-058-gate-ledger-03-m0",
        "roster_id": "bd-058.verify-bundle.v1",
        "cut": cut,
        "mode": "gate-ledger-03-m0-v1",
        "entrypoint": "external_binary",
        "oracles": [],
        "fixtures": ["cases"],
        "sources": {"fault-schedule": schedule_path},
        "controls": [step.name for step in [*faults, *controls]],
        "steps": [
            *faults,
            step("matrix-complete", f"{len(order)} boundaries in order, {len(schedule)} cases"),
            step("restore-and-retry",
                 f"witnessed head, value {value}; the retry finds the original, value {value}, frames 1"),
            step("replay-two-rules",
                 ", ".join(f"{number} of {quantum} st" for number, quantum in quanta) + f"; {len(quanta)} digests"),
            step("decode-at-limit", f"{limits['decoded_bytes']} bytes"),
            step("arithmetic-at-quota", f"{limits['checked_arithmetic_steps']} operations"),
            step("transitions-at-limit", f"{limits['same_timestamp_transitions']} transitions"),
            step("pivots-at-limit", f"{limits['pivots_or_iterations']} pivots"),
            *controls,
        ],
    }


def auth_journal(given, name):
    return journal_frames(given["scope"], [given["records"][record] for record in given["journals"][name]])


def journal_frames(scope, records):
    """The frames that §13.4 publishes for a list of records, in order. The same occurrence again adds nothing, and a
    known transition under another name is an alias that repeats the first disposition. A record names the epoch of its
    writer, if that was not the cell's first."""
    frames, named, first = [], set(), {}
    names = ("occurrence", "effect", "transition", "phase", "predecessor")
    world, previous = {"Sim": [scope["run"], scope["world"]]}, {"kind": "genesis"}
    for record in records:
        if record["occurrence"] in named:
            continue
        named.add(record["occurrence"])
        sequence, original = str(len(frames)), first.get(record["transition"])
        disposition = original["disposition"] if original else "Refused" if record.get("refused") else "Committed"
        payload = jcs({"schema": "fquarry.journal-effect.v1", "semantics": record["body"], "original": original})
        body = jcs({
            "schema": "fquarry.journal-frame.v1", "cell": scope["cell"], "world": world, "cut": scope["cut"],
            "epoch": record.get("epoch", "1"), "sequence": sequence, "previous": previous, "body": blake3(payload),
            "body_bytes": str(len(payload)), "disposition": disposition,
            "identity": {key: record.get(key) for key in names},
        })
        framed = b"FQRY\0\1" + len(body).to_bytes(8, "big") + body
        head = blake3(framed + zlib.crc32(framed).to_bytes(4, "big"))
        if disposition == "Committed":
            first.setdefault(record["transition"], {"frame": head, "sequence": sequence, "disposition": disposition})
        frames.append({"head": head, "payload": payload, "occurrence": record["occurrence"], "alias": bool(original),
                       "refused": disposition == "Refused", "says": json.loads(record["body"])})
        previous = {"kind": "head", "digest": head}
    return frames


def auth_panel(given, case):
    """§33.5's outcome of a forecast case, and its scores in panel order. The first that applies counts: who signed the
    end of the journal, whether these are the signed bytes, whether every owed forecast is there and in time, and
    whether the first prints give the reporter's scores."""
    listed, shown, bodies = (auth_journal(given, case[key]) for key in (
        "listed", "shown", "payloads" if "payloads" in case else "shown"))
    if "signed" not in case:
        return "MissingTrustedTerminal", []
    signed = auth_journal(given, case["signed"])
    if len(shown) > len(signed):
        return "MissingTrustedTerminal", []
    if len(shown) < len(signed):
        return "UnverifiableScope", []
    if [(frame["head"], frame["payload"]) for frame in signed] != [
            (frame["head"], body["payload"]) for frame, body in zip(shown, bodies, strict=True)]:
        return "LineageMismatch", []
    if {frame["occurrence"] for frame in listed} != {frame["occurrence"] for frame in shown}:
        return "UnverifiableScope", []
    entered = {(frame["says"]["opportunity"], frame["says"]["author"]): frame for frame in shown if not frame["alias"]}
    opportunities = {each["id"]: each for each in given["panel"]["opportunities"]}
    owed = [(name, author) for name, each in opportunities.items() for author in each["authors"]]
    if entered.keys() - set(owed):
        return "LineageMismatch", []
    if set(owed) - entered.keys():
        return "UnverifiableScope", []
    first = {each["opportunity"]: each for each in given["releases"][case["releases"]]["releases"]
             if each["vintage"] == "1"}
    bounds = [each["deadline"] for each in opportunities.values()] + [each["known_from"] for each in first.values()]
    if int(case["intake"]) >= min(map(int, bounds)):
        return "UnwitnessedTime", []
    due = [key for key in owed if not entered[key]["refused"]]
    claims = {(each["opportunity"], each["author"]): each for each in given["scores"][case["scores"]]["scores"]}
    if set(due) - claims.keys():
        return "UnverifiableScope", []
    if {name for name, _ in due} - first.keys():
        return "SourceUnavailable", []
    if any(claims[key]["vintage"] != "1" for key in due):
        return "VintageDiscrepancy", []

    def ratio(wire):
        return Fraction(int(wire["num"]), int(wire["den"]))

    scores = []
    for key in due:
        event, claim = opportunities[key[0]], claims[key]
        occurred = ratio(first[key[0]]["value"]) > ratio(event["threshold"])
        own = (ratio(entered[key]["says"]["probability"]) - occurred) ** 2
        gain = (ratio(event["baseline"]) - occurred) ** 2 - own
        assert (ratio(claim["brier"]), ratio(claim["gain"])) == (own, gain), (case["name"], key)
        assert claim["value"] == first[key[0]]["value"] and claim["unit"] == event["unit"], (case["name"], key)
        scores.append(f"{key[1]} on {key[0]} {own}, gain {gain}")
    assert claims.keys() == set(due), case["name"]
    return "VerifiedWithinScope", scores


def auth_shipment(given, case):
    """The outcome of a scoped replay (G-REPLAY-1): the asked world has to be the recorded one, and the asked class no
    stronger. Then what the stock is after each new ticket."""
    order = ["Exact", "BitwisePortable", "DeterministicPerIsa"]
    if case.get("world", given["scope"]["world"]) != given["scope"]["world"]:
        return "UnverifiableScope", ""
    if order.index(case.get("class", given["scope"]["class"])) < order.index(given["scope"]["class"]):
        return "UnverifiableScope", ""
    stock = given["reservation"]["resources"]["stock"]
    opening = physical = int(stock["opening"])
    reserved = tickets = 0
    for frame in auth_journal(given, case["shown"]):
        (operation, amounts), = frame["says"]["operation"].items()
        tons = 0 if frame["alias"] else int(amounts["amounts"]["stock"])
        if operation == "Reserve":
            reserved += tons
        else:
            assert operation == "Fulfil"
            physical, reserved, tickets = physical - tons, reserved - tons, tickets + (not frame["alias"])
        assert 0 <= reserved <= physical
    return "VerifiedWithinScope", f"{stock['unit']} {opening} to {physical}, {reserved} reserved, tickets {tickets}"


def auth_04(load, _digest):
    """The 14 cases of GATE-AUTH-04 (§33.9), three more of §33.5's outcomes, and the scoped replay of GATE-LEDGER-01's
    shipment. The outcome of each case is written down in the fixture and worked out here from §33.5, together with
    every frame that the ledger has to publish. No second program implements the witness, so there is no oracle."""
    given = load("cases")
    cut = "cut.m0.gate_auth_04.v1"
    context = {"cell": given["scope"]["cell"], "world": {"Sim": [given["scope"]["run"], given["scope"]["world"]]},
               "cut": given["scope"]["cut"]}
    assert given["panel"]["context"] == context
    assert {key: given["reservation"][key] for key in context} == context
    configuration = blake3(b"fquarry.reservation-config.v1\0" + jcs(given["reservation"]))
    for name, record in given["records"].items():
        says = json.loads(record["body"])
        assert jcs(says).decode() == record["body"], name
        assert says.get("configuration", configuration) == configuration, (name, configuration)
        assert effect_fingerprint(record) == record["fingerprint"], (name, effect_fingerprint(record))

    codes = {outcome: f"FQUARRY-REF-{code}" for outcome, code in (
        ("MissingTrustedTerminal", 233), ("UnverifiableScope", 233), ("LineageMismatch", 232), ("UnwitnessedTime", 308),
        ("SourceUnavailable", 309), ("VintageDiscrepancy", 222), ("VerifiedWithinScope", None)) if code}

    def replayed(case):
        shown = auth_journal(given, case["shown"])
        retries = sum(frame["alias"] for frame in shown)
        if "scores" in case:
            outcome, scores = auth_panel(given, case)
            says = "; ".join([*scores, f"refused {sum(frame['refused'] for frame in shown)}"])
        else:
            outcome, says = auth_shipment(given, case)
        assert outcome == case["outcome"], (case["name"], outcome)
        if outcome in codes:
            alone = "" if "signed" in case else ", LocalHistorical"
            return external_step(cut, case["name"], outcome + alone, codes[outcome])
        found = f"{outcome} at {shown[-1]['head']}: {says}; frames {len(shown)}, retries {retries}"
        return external_step(cut, case["name"], found)

    first = given["cases"][0]
    roster = {"schema": "fquarry.journal-roster.v1", "context": context, "occurrences": [
        {key: given["records"][name][key] for key in ("occurrence", "fingerprint")}
        for name in given["journals"][first["listed"]]]}
    roots = ", ".join(f"{name} {blake3(jcs(value))}" for name, value in (
        ("roster", roster), ("panel", given["panel"]), ("releases", given["releases"][first["releases"]])))

    return {
        "gate": "GATE-AUTH-04",
        "scope": "bd-009-gate-auth-04-m0",
        "roster_id": "bd-009.verify-bundle.v1",
        "cut": cut,
        "mode": "gate-auth-04-m0-v1",
        "entrypoint": "external_binary",
        "oracles": [],
        "fixtures": ["cases"],
        "steps": [external_step(cut, "provisioned-roots", roots), *map(replayed, given["cases"])],
    }


def bitcoin_time(proof):
    """The second before which the subject of a time proof existed (ADR-FCST-02). The steps have to lead to the Merkle
    root of the first of 13 headers, each header has to name the one before it and to carry the work that it claims, at
    least a quarter of the difficulty of December 2026, and the median time of the eleven after the first counts."""
    assert proof["schema"] == "fquarry.time_anchor.v1"
    reached = bytes.fromhex(proof["subject"])
    for step in proof["steps"]:
        if step == "sha256":
            reached = hashlib.sha256(reached).digest()
        else:
            (side, text), = step.items()
            reached = {"append": reached + bytes.fromhex(text), "prepend": bytes.fromhex(text) + reached}[side]
    headers = [bytes.fromhex(header) for header in proof["headers"]]
    assert len(headers) == 13 and reached == headers[0][36:68]

    def target(bits):
        return (bits & 0xFFFFFF) << 8 * ((bits >> 24) - 3)

    previous = headers[0][4:36]
    for header in headers:
        own = target(int.from_bytes(header[72:76], "little"))
        assert header[4:36] == previous and own <= target(0x17085C24)
        previous = hashlib.sha256(hashlib.sha256(header).digest()).digest()
        assert int.from_bytes(previous, "little") <= own
    return sorted(int.from_bytes(header[68:72], "little") for header in headers[1:12])[5]


def log_entry(salt, commitment) -> str:
    """The entry of a forecast's commitment in a public manifest. Nobody can tell what it is without the salt."""
    parts = [b"fquarry.commitment_entry.v1", b"Forecast", bytes.fromhex(salt), bytes.fromhex(commitment)]
    return hashlib.sha256(b"".join(len(part).to_bytes(8, "big") + part for part in parts)).hexdigest()


def day1_tape():
    """The original Day-1 tape: its files by name, the digest of its roster, and for every row its name, the digest of
    its commitment and the nanosecond before which Bitcoin carried that. A row that ended in a disposition has only its
    name. `fcst_day1` holds these files to the rules."""
    home = "registries/day1_tape"
    roster = (REPO / home / "roster.json").read_bytes()
    files, rows = {}, []
    for name in (row["opportunity"] for row in json.loads(roster)["rows"]):
        if (REPO / home / f"dispositions/{name}.json").exists():
            files[f"{name.replace('.', '-')}-disposition"] = f"{home}/dispositions/{name}.json"
            rows.append((name, None, None))
            continue
        own = {"commitment": f"commitments/{name}/commitment.json",
               **{part.replace("_", "-"): f"commitments/{name}/{part}.bin"
                  for part in ("distribution", "baseline", "as_of_inputs")},
               "witness": f"witnesses/{name}.json", "time-proof": f"witnesses/{name}.time.json"}
        files |= {f"{name.replace('.', '-')}-{part}": f"{home}/{path}" for part, path in own.items()}
        digest = blake3((REPO / home / own["commitment"]).read_bytes())
        evidence = json.loads((REPO / home / own["time-proof"]).read_bytes())
        assert log_entry(evidence["salt"], digest) in evidence["manifest"]["entries"], name
        assert evidence["proof"]["subject"] == hashlib.sha256(jcs(evidence["manifest"])).hexdigest(), name
        rows.append((name, digest, bitcoin_time(evidence["proof"]) * 10**9))
    return files | {"roster": f"{home}/roster.json", "tape-header": f"{home}/tape_header.json"}, blake3(roster), rows


def fcst_segment(given, tape, row) -> str:
    """The segment that the commitment to a roster row names."""
    return tape.get("segment", given["commitment"]["segments"][row["lead_class"]])


def fcst_tape(given, tape, inputs=None):
    """The rows of a tape's roster, its digest, and the digest of each forecast's commitment (§11.4)."""
    dates = {"intake_deadline_ns": tape["intake_deadline"],
             "earliest_disclosure_lower_bound_ns": tape["earliest_disclosure"]}
    roster = given["roster"] | {"rows": [row | dates for row in given["roster"]["rows"]]}
    digest, says = blake3(jcs(roster)), given["commitment"]

    def stream(role, text):
        return {"role": role, "byte_len": len(text.encode()), "blake3": blake3(text.encode())}

    return roster["rows"], digest, [blake3(jcs({
        **{key: says[key] for key in ("schema", "author", "model", "valid_at")},
        **{key: row[key] for key in ("opportunity", "lane", "lead_class", "resolver")},
        "segment": fcst_segment(given, tape, row),
        "roster_digest": digest,
        "unit": row["publisher_unit"],
        "target_vintage": row["outcome_vintage"],
        "baseline": row["scoring_baseline"]["baseline_id"],
        "distribution_manifest": stream("distribution", forecast["distribution"]),
        "baseline_manifest": stream("baseline", forecast["baseline"]),
        "input_manifest": stream("as_of_inputs", inputs or says["inputs"]),
        "known_at": {"lower_bound_ns": says["known_from"], "upper_bound_ns": tape["known_until"]},
    })) for row, forecast in zip(roster["rows"], given["forecasts"], strict=True)]


def fcst_import(given, case, tape, proven):
    """Why §11.4 refuses the tape of a case, or None: first who signed what, then when it existed."""
    change, (rows, _, committed) = case.get("change"), fcst_tape(given, tape)
    if change == "no-trust-file":
        return 308, "independent witness trust root not configured"
    if change == "other-forecast":
        return 308, "pinned Distribution stream BLAKE3 digest mismatch"
    shown = fcst_tape(given, tape, '{"as_of":"2026-12-31"}')[2][0] if change == "other-inputs" else committed[0]
    if shown != committed[change == "witness-of-the-next-row"]:
        return 308, "does not match recomputed commitment"
    if change == "no-time-proof":
        return 308, "absent; the signature alone does not show when"
    if change == "proof-of-another-day":
        return 308, "the time proof is not for manifest 2"
    if change == "earlier-time":
        return 308, "the stated upper bound differs"
    lead_class = {}  # of each segment
    for row in rows:
        if lead_class.setdefault(fcst_segment(given, tape, row), row["lead_class"]) != row["lead_class"]:
            return 222, "a nowcast needs a segment of its own"
        if proven >= int(row["intake_deadline_ns"]):
            return 308, "late intake (N1)"
        if proven >= int(row["earliest_disclosure_lower_bound_ns"]):
            return 222, "early publication (N5)"
        assert row["lead_class"] != "StrictForesight" or proven < int(given["commitment"]["valid_at"])
        if proven < int(tape["known_until"]):
            return 222, "future ancestor (N7)"
    return None


def fcst_monitor(given) -> str:
    """What the monitor of the DOT lane has to say (GATE-FCST-03)."""
    audited, target, months, panel = (given[key] for key in ("audited_items", "target_items", "months", "panel"))
    rho, p_bad = Fraction(given["rho"]), Fraction(given["p_bad"])
    monthly = next(m for m in count(1) if months * m / (1 + (m - 1) * rho) >= target)
    cutoffs = [next(a for a in count() if num_at_most(panel, a + 1, p_bad) > Fraction(1, 20 * j * (j + 1)))
               for j in (1, 2)]
    assert audited < target  # Otherwise the claim is not Pending any more, and a promotion has another answer.
    return (f"skill claim Pending: {audited} of {target} effective items audited, at least {monthly} a month for {months} "
            f"months needed; promotion FQUARRY-REF-223, score without a witness FQUARRY-REF-308; "
            f"a panel of {panel} passes with at most {cutoffs[0]}, then {cutoffs[1]}")


def fcst_01(load, _digest):
    """GATE-FCST-01 (§11.7): the import of the original Day-1 tape, and on the fixture tape P1, N1 to N7, the archive
    without a first print, and what else an importer or a resolver could be told. Every outcome is written down in the
    fixture and worked out here, and the commitments have to be the ones that Bitcoin carries. No second program
    implements these rules: no oracle."""
    given = load("cases")
    cut = "cut.m0.gate_fcst_01.v1"
    sources = {"time-proof": "crates/fquarry-ledger/examples/gate_fcst_01_time_proof.json",
               "forecast-lanes": "registries/forecast_lanes.toml"}
    assert given["roster"]["lanes_file_digest"] == blake3((REPO / sources["forecast-lanes"]).read_bytes())
    tapes = {tape["name"]: tape for tape in given["tapes"]}

    # Nothing in a fixture is secret, so each commitment is its own salt.
    entries = sorted(log_entry(each, each) for tape in given["tapes"] for each in fcst_tape(given, tape)[2])
    subject = hashlib.sha256(jcs({"schema": "fquarry.commitment_manifest.v1", "sequence": 1, "previous": None,
                                  "entry_count": len(entries), "entries": entries})).hexdigest()
    proof = json.loads((REPO / sources["time-proof"]).read_text())
    proven = bitcoin_time(proof) * 10**9
    assert (subject, str(proven)) == (given["proof"]["subject"], given["proof"]["upper_bound"])
    assert subject == proof["subject"]

    def misses(release):
        """How far the forecast and the baseline of a release's row are from it, in hundredths."""
        at = [row["opportunity"] for row in given["roster"]["rows"]].index(release["opportunity"])
        return [abs(int(json.loads(given["forecasts"][at][which])["median_scaled"]) - int(release["value"]))
                for which in ("distribution", "baseline")]

    def outcome(case):
        """What a case leaves, or the step that refuses it, the code, the reason and what is left then."""
        tape = tapes[case.get("tape", "main")]
        if refusal := fcst_import(given, case, tape, proven):
            return "import", *refusal, "nothing is stored"
        due = {row["opportunity"]: row for row in fcst_tape(given, tape)[0]}
        closed, last = {}, ""
        for number, name in enumerate(case.get("releases", []), 1):
            release, change = given["releases"][name], case.get("change")
            signed, row = release, due[release["opportunity"]]
            if number == len(case["releases"]) and change:
                signed = {"other-release-witnessed": given["releases"]["archive"], "release-unwitnessed": None,
                          "first-print-denied": release, "last-row-omitted": release}[change]
                release = release | ({"first_print_available": False} if change == "first-print-denied" else {})
            at = release["opportunity"]
            why = None
            if at in closed:
                return "resolve", 222, f"already closed as `{closed[at]}`", f"the row stays {closed[at]}"
            if release["edition"] != row["outcome_vintage"]:
                why = "wrong revision (N6)"
            elif signed is None:
                why = "missing independent publication_witness"
            elif (signed["opportunity"], signed["cell"]) != (at, release["cell"]):
                why = "publication witness covers opportunity"
            elif signed["first_print_available"] != release["first_print_available"]:
                why = "publication witness says first_print_available"
            elif proven >= int(release["disclosed"]):
                why = "early publication (N5)"
            if why:
                return "resolve", 222, why, "the first print still scores {} against {}".format(
                    *misses(given["releases"]["first"]))
            closed[at] = "Resolved" if release["first_print_available"] else "Unresolved"
            last = f"Resolved: misses {release['value']} by {{}}, the baseline by {{}}".format(
                *misses(release)) if release["first_print_available"] else "Unresolved: score withheld"
        if not case.get("audit"):
            return last
        if case.get("change") == "last-row-omitted":
            return "audit", 222, "pre-capture omission (N4)", f"{len(closed)} of {len(due)} due rows closed"
        assert closed.keys() == due.keys()
        return f"{len(closed)} of {len(due)} due rows closed: {', '.join(closed.values())}"

    def step(case):
        gives = outcome(case)
        if isinstance(gives, str):
            assert gives == case["outcome"], (case["name"], gives)
            return external_step(cut, case["name"], gives)
        at, code, because, left = gives
        assert {"step": at, "code": code, "because": because} == case["refused"], (case["name"], gives)
        return external_step(cut, case["name"], f"{at} refused: {because}; {left}", f"FQUARRY-REF-{code}")

    _, roster, committed = fcst_tape(given, tapes["main"])
    tape = f"roster {roster}, commitments {', '.join(committed)}, manifest {subject}, proven before {proven}"
    files, day1_roster, day1_rows = day1_tape()
    original = f"roster {day1_roster}: " + ", ".join(
        f"{name} {commitment} before {bound}" if commitment else f"{name} without a forecast"
        for name, commitment, bound in day1_rows)
    return {
        "gate": "GATE-FCST-01",
        "scope": "bd-020-gate-fcst-01-m0",
        "roster_id": "bd-020.verify-bundle.v2",
        "cut": cut,
        "mode": "gate-fcst-01-m0-v2",
        "entrypoint": "external_binary",
        "oracles": [],
        "fixtures": ["cases"],
        "sources": sources | {"witness-trust": "registries/witness_trust.json"} | files,
        "provenance": dict.fromkeys(files, "pinned_empirical"),
        "steps": [external_step(cut, "original-tape", f"{original}; 0 of {len(day1_rows)} due rows closed",
                                world="Reality"),
                  external_step(cut, "provisioned-tape", tape), *map(step, given["cases"]),
                  external_step(cut, "dot-monitor", fcst_monitor(given["monitor"]))],
    }


def fcst_day1(load, _digest):
    """GATE-FCST-01 (§11.4, §11.7), BD-048's half: the original Day-1 tape. The lanes, the roster that was fixed before
    any forecast, the witnessed commitment of every row, the sealed tape, and controls that combine files of the tape
    that do not belong together. Each answer is worked out here from the files that the command names. Only the program
    checks the Ed25519 signatures; `cases.toml` says who else did. No second program implements these rules: no oracle."""
    cut, home, cases = "cut.m0.gate_fcst_01_day1.v1", "registries/day1_tape", load("cases")["cases"]
    lanes_file, trust_file = "registries/forecast_lanes.toml", "registries/witness_trust.json"

    def document(path):
        """A stored JSON document and its digest. It has to be canonical already."""
        raw = (REPO / path).read_bytes()
        value = json.loads(raw)
        assert jcs(value) == raw, path
        return value, blake3(raw)

    lanes = tomllib.loads((REPO / lanes_file).read_text())
    lanes_digest = blake3((REPO / lanes_file).read_bytes())
    lane_ids = [lane["id"] for lane in lanes["lanes"]]
    assert lane_ids == [f"RL-AGG-{number:02}" for number in range(1, 6)] and lanes["operating_skill_claim"] is False
    (roster, roster_digest), (trust, _) = document(f"{home}/roster.json"), document(trust_file)
    rows = {row["opportunity"]: row for row in roster["rows"]}
    assert len(rows) == len(roster["rows"]) and all(row["due"] for row in rows.values())
    assert roster["lanes_file_digest"] == lanes_digest
    assert not roster["synthetic"] and not trust["synthetic_fixture_only"]

    def committed(path):
        """A commitment, its digest and its row, which was fixed by somebody else and which it has to match."""
        value, digest = document(path)
        row = rows[value["opportunity"]]
        assert value["roster_digest"] == roster_digest and row["lane"] in lane_ids
        assert all(value[key] == row[key] for key in ("lane", "lead_class", "resolver"))
        assert (value["unit"], value["target_vintage"], value["baseline"]) == (
            row["publisher_unit"], row["outcome_vintage"], row["scoring_baseline"]["baseline_id"])
        assert value["author"] not in (roster["roster_principal"], trust["witness_principal"])
        return value, digest, row

    def other_stream(value, files):
        """Which of the byte streams is not the one that the commitment pins, or None."""
        for (role, key), path in zip((("Distribution", "distribution_manifest"), ("Baseline", "baseline_manifest"),
                                      ("AsOfInputs", "input_manifest")), files, strict=True):
            stream = (REPO / path).read_bytes()
            if len(stream) != value[key]["byte_len"]:
                return f"pinned {role} stream byte_len mismatch"
            if blake3(stream) != value[key]["blake3"]:
                return f"pinned {role} stream digest mismatch"
        return None

    def streams(name):
        return [f"{home}/commitments/{name}/{stream}.bin" for stream in ("distribution", "baseline", "as_of_inputs")]

    def witnessed(given):
        """What `check-witness` has to say about its files: the time bounds of the row, or the code and the reason."""
        if "--witness-config" not in given:
            return 308, "witness trust root is not configured"
        value, digest, row = committed(given["--commitment"])
        record, record_digest = document(given["--witness-record"])
        assert all(record[key] == trust[key] for key in ("trust_root_id", "witness_principal"))
        assert (record["purpose"], record["time_proof_source"]) == ("forecast_intake_witness", "independent_witness")
        if record["commitment_digest"] != digest:
            return 308, "does not bind commitment"
        if "--time-evidence" not in given:
            return 308, "has no time evidence"
        evidence, _ = document(given["--time-evidence"])
        manifest, proof = evidence["manifest"], evidence["proof"]
        entries = manifest["entries"]
        if log_entry(evidence["salt"], digest) not in entries:
            return 308, f"manifest {manifest['sequence']} does not hold this commitment"
        assert entries == sorted(set(entries)) and manifest["entry_count"] == len(entries)
        assert proof["subject"] == hashlib.sha256(jcs(manifest)).hexdigest()
        assert record["proof_digest"] == blake3(jcs(proof))
        bound, deadline = bitcoin_time(proof) * 10**9, int(row["intake_deadline_ns"])
        # Both inequalities are strict (ADR-FCST-02), the inputs are older, and a strict forecast precedes its period.
        assert bound < min(deadline, int(row["earliest_disclosure_lower_bound_ns"]))
        assert int(value["known_at"]["upper_bound_ns"]) <= bound
        assert row["lead_class"] == "RegisteredNowcast" or deadline <= int(value["valid_at"])
        return {"status": "ok", "witness_id": record["witness_id"], "witness_digest": record_digest,
                "commitment_digest": digest, "witness_upper_bound_ns": str(bound),
                "intake_deadline_ns": row["intake_deadline_ns"],
                "earliest_disclosure_lower_bound_ns": row["earliest_disclosure_lower_bound_ns"]}

    def sealed(given):
        """What `verify-tape` has to say. The header follows from the other files of the tape."""
        if "--witness-config" not in given:
            return 222, "trust_status"
        entries = []
        for name in sorted(rows):
            value, digest, _ = committed(f"{home}/commitments/{name}/commitment.json")
            assert value["opportunity"] == name and other_stream(value, streams(name)) is None
            files, witness = [path.removeprefix(f"{home}/") for path in streams(name)], f"witnesses/{name}.json"
            entries.append({
                "opportunity": name, "kind": "commitment",
                "manifest_path": f"commitments/{name}/commitment.json", "manifest_digest": digest,
                "witness_path": witness, "witness_digest": document(f"{home}/{witness}")[1],
                **dict(zip(("distribution_path", "baseline_path", "input_path"), files)),
            })
        says = {"codec_version": "rfc8785-jcs-v1", "digest_algorithm": "blake3-256", "lanes_file_digest": lanes_digest,
                "roster_digest": roster_digest, "trust_status": "owner_witness_provisioned", "due_rows": len(rows),
                "committed_rows": len(rows), "disposition_rows": 0}
        header, digest = document(f"{home}/tape_header.json")
        assert header == {"schema": "fquarry.day1_forecast_tape.v1", "synthetic": False, "open_rows": 0,
                          "entries": entries, **says}
        return {"status": "ok", "header_digest": digest, **says}

    def answer(words):
        (_, command), given = words[:2], dict(zip(words[2::2], (word.removeprefix("@") for word in words[3::2])))
        if command == "check-lanes":
            assert (given["--file"], given["--expected-digest"]) == (lanes_file, lanes_digest)
            return {"status": "ok", "schema_version": lanes["schema_version"], "lane_count": 5, "lane_ids": lane_ids,
                    "lanes_file_digest": lanes_digest, "operating_skill_claim": False}
        if command == "freeze-roster":
            return {"status": "ok", "roster_id": roster["roster_id"], "lanes_file_digest": lanes_digest,
                    "roster_digest": roster_digest, "row_count": len(rows), "synthetic": False}
        if command == "write-commitment":  # Only a control has this step: `sealed` compares the streams of every row.
            value, _, _ = committed(given["--spec"])
            return 308, other_stream(value, [given[flag] for flag in ("--dist", "--baseline", "--inputs")])
        return {"check-witness": witnessed, "verify-tape": sealed}[command](given)

    exits = refusal_exits()
    hints = {222: "fquarry forecast audit --lane L --show-vintages", 308: "fquarry forecast due --lane L"}  # §11.6

    def step(case):
        gives = answer(case["words"])
        if isinstance(gives, dict):
            return external_step(cut, case["name"], jcs(gives).decode(), world="Reality")
        code, because = gives
        refusal = f"FQUARRY-REF-{code}"
        assert case["mentions"] == {"/message": [because]}, (case["name"], gives)
        says = {"status": "refused", "exit_code": exits[refusal], "refusal_code": refusal, "message": [because],
                "next_action": hints[code]}
        return external_step(cut, case["name"], jcs(says).decode(), refusal, world="Sim")

    shown = [case["name"] for case in cases if case["words"][1] == "check-witness" and "mentions" not in case]
    assert shown == list(rows), "every row of the roster has its own step"
    files, _, _ = day1_tape()
    return {
        "gate": "GATE-FCST-01",
        "scope": "bd-048-gate-fcst-01-m0",
        "roster_id": "bd-048.verify-bundle.v1",
        "cut": cut,
        "mode": "shipped-programs-m0-v1",
        "entrypoint": "external_binary",
        "oracles": [],
        "fixtures": ["cases"],
        "sources": {"forecast-lanes": lanes_file, "witness-trust": trust_file, **files},
        "runner_inputs": ["xtask-build"],
        "provenance": dict.fromkeys(files, "pinned_empirical"),
        "steps": [*map(step, cases)],
    }


# The predicate kinds in the order of §38.4, which is the order inside a set.
DATA_KINDS = ["CaPrc2207g", "ToarcMunicipal", "AgencySuppression", "PiiStripRequired", "TenantOperatorOnly",
              "DealCleanRoom"]


def data_digest(domain, payload) -> str:
    """BLAKE3 over a payload behind its domain, which its length precedes."""
    return blake3(len(domain).to_bytes(8, "big") + domain.encode() + payload)


def data_predicates(given, names, revision=None) -> str:
    """The digest of a predicate set."""
    def place(predicate):
        kind, *more = predicate["kind"].values()
        return DATA_KINDS.index(kind), more, *(
            predicate[key] for key in ("support", "applicability", "authority", "release_context"))
    body = {"artifact_summary": sorted((given["predicates"][name] for name in set(names)), key=place),
            "scoped_predicates": {}} | ({"revision_witness": revision} if revision else {})
    return data_digest("fquarry.data_contract.predicate_set.v1", jcs(body))


def data_notice(given, request, rows) -> str:
    """The digest of the FMT-NOTICE-1 bundle that names every T2 record of a request."""
    keys = ["source_id", "record_licence_id", "attribution_text", "terms_url"]
    entries = [entry for entry in given["record_notices"] if entry["source_id"] in request["source_ids"]]
    for row in rows:
        if (tier := row["licence"])["tier"] == "T2OpenAttribution":
            entry = [row["source_id"], tier["licence_id"], tier["required_notice"], row["terms_url"]]
            changed = {"change_note": "Modified/derived for FrankenAggregates"} if tier["change_note"] else {}
            entries.append(dict(zip(keys, entry, strict=True)) | changed)
    entries.sort(key=lambda entry: [entry[key] for key in keys])
    corpus, recipient = request["corpus_id"], request["recipient"]
    text = (f"# FrankenAggregates FMT-NOTICE-1 Attribution Notice\ncorpus_id: {corpus}\nrecipient: {recipient}\n"
            f"entry_count: {len(entries)}\n\n")
    for entry in entries:
        text += "- source_id: {}\n  licence_id: {}\n  attribution: {}\n  terms_url: {}\n".format(
            *(entry[key] for key in keys))
        text += f"  change_note: {entry['change_note']}\n" if "change_note" in entry else ""
    names = {"format": "FMT-NOTICE-1", "corpus_id": corpus, "recipient": recipient, "entries": entries}
    return data_digest("fquarry.data_contract.fmt_notice_1.v1", text.encode() + b"\0" + jcs(names))


def data_rank(rows) -> int:
    """The rank of a matrix of fractions."""
    rows, rank = [list(row) for row in rows], 0
    for column in range(len(rows[0]) if rows else 0):
        pivot = next((row for row in rows[rank:] if row[column]), None)
        if pivot:
            rows.remove(pivot)
            rows = [[a - b * row[column] / pivot[column] for a, b in zip(row, pivot, strict=True)] for row in rows]
            rows.insert(rank, pivot)
            rank += 1
    return rank


def data_recovered(totals, known):
    """The operations that follow from the totals and the known ones: their unit vectors lie in the row space."""
    pits = sorted({pit for total in totals for pit in total} - set(known))
    rows = [[Fraction(pit in total) for pit in pits] for total in totals]
    return [pit for pit in pits if data_rank([*rows, [Fraction(pit == each) for each in pits]]) == data_rank(rows)]


def data_two_way(sums, left=(), right=()) -> bool:
    """Whether the sums split into two families in each of which any two are nested or have no cell in common."""
    if not sums:
        return True
    one, *rest = sums

    def fits(family):
        return all(one <= other or other <= one or not one & other for other in family)
    return (fits(left) and data_two_way(rest, (*left, one), right)
            or fits(right) and data_two_way(rest, left, (*right, one)))


def data_fillings(sums):
    """Every way to fill the cells of `sums`, pairs of cells and a total, with whole numbers from 0 up."""
    if any(total < 0 or total and not cells for cells, total in sums):
        return
    if not (left := [each for each in sums if each[0]]):
        yield {}
        return
    cells, total = min(left, key=lambda each: len(each[0]))
    cell = min(cells)
    most = min(total for cells, total in left if cell in cells)
    for value in [total] if len(cells) == 1 else range(most + 1):
        less = [(cells - {cell}, total - value) if cell in cells else (cells, total) for cells, total in left]
        for filling in data_fillings(less):
            yield filling | {cell: value}


def data_table_refusal(given, names):
    """What the releases of one table give away together: the reason and the cell of a refusal, or None."""
    tables, sums = [given["tables"][name] for name in names], []
    values = tables[0]["values"]
    every = {(row, column) for row, line in enumerate(values) for column in range(len(line))}
    for table in tables:
        assert table["values"] == values and table["table_id"] == tables[0]["table_id"]
        withheld = every if table["withheld"] == "all" else set(map(tuple, table["withheld"]))
        printed = [frozenset(map(tuple, cells)) for cells in table.get("sums", [])]
        if table.get("line_totals", True):
            printed += [frozenset(cell for cell in every if cell[axis] == line)
                        for axis in (0, 1) for line in {cell[axis] for cell in every}]
        sums += [cells & withheld for cells in printed]
    if not data_two_way(sums):
        return "withheld_cells_not_auditable", ""
    seen = {}
    for filling in data_fillings([(cells, sum(values[row][column] for row, column in cells)) for cells in sums]):
        for cell, value in filling.items():
            low, high = seen.get(cell, (value, value))
            seen[cell] = min(low, value), max(high, value)
    # One value is left, or a range of at most a fifth of its upper end (BD-019.09).
    exposed = [cell for cell, (low, high) in sorted(seen.items()) if low == high or 5 * (high - low) <= high]
    return ("withheld_cell_exposed", "row {}, column {}".format(*exposed[0])) if exposed else None


def data_broken(given, case, request, rows):
    """Every rule that a request breaks: the code, the guard and the reason, with what the refusal has to name."""
    broken, tiers = [], {row["source_id"]: row["licence"] for row in rows}
    kinds = {given["predicates"][name]["kind"]["kind"]: given["predicates"][name]["kind"]
             for name in case.get("predicates", [])}
    public = request["release_purpose"] in ("public_export", "public_generator")

    def breaks(code, because, names="", guard="G-DATA-CONF"):
        broken.append((code, because, f"{guard}: {because}" + f", {names}" * bool(names)))

    # §38.4 and §38.7: a banned source never enters; T3 leaves as facts and short quotations only; T2 leaves with a
    # notice that names every licence and is bound to the recipient; every source needs a grant for this use and moment.
    for row in rows:
        if tiers[row["source_id"]]["tier"] == "T4Banned":
            breaks(251, f"t4_banned_{row['licence']['reason']}", f"use {row['clean_alternative']}", "G-DATA-LIC")
    if caps := [tier["max_verbatim_bytes"] for tier in tiers.values() if tier["tier"] == "T3IsolatedOrFactsOnly"]:
        if request["export_mode"] == "raw_or_expressive":
            breaks(264, "t3_raw_export_forbidden", guard="G-DATA-LIC")
        if request.get("verbatim_bytes", 0) > min(caps):
            breaks(264, "t3_verbatim_cap_exceeded", guard="G-DATA-LIC")
    if any(tier["tier"] == "T2OpenAttribution" for tier in tiers.values()):
        notice = case.get("notice", {})
        named = [[each["source_id"], each["record_licence_id"]] for each in given["record_notices"]] + [
            [source, tier.get("licence_id")] for source, tier in tiers.items()]
        if not notice.get("bundle", True):
            breaks(253, "missing_fmt_notice_1", guard="G-DATA-LIC")
        if notice.get("recipient", request["recipient"]) != request["recipient"]:
            breaks(253, "notice_recipient_changed", guard="G-DATA-LIC")
        if "without" in notice:
            breaks(253, "missing_required_notice", guard="G-DATA-LIC")
        if any(licence not in named for licence in request.get("required_record_licences", [])):
            breaks(253, "missing_per_record_licence", guard="G-DATA-LIC")
    grant = given["grant"] | case.get("grant", {})
    covered = int(grant["valid_start_ns"]) <= int(given["accessed"]) < int(grant["valid_end_ns"])
    allowed = {source for source, tier in tiers.items() if tier["tier"] != "T4Banned"}
    if allowed - set(case.get("granted", allowed)) or not covered:
        breaks(253, "uncovered_source_grant", guard="G-DATA-LIC")

    # §21, §26.4, ADJ-E1-22 and ADJ-E1-24: each compartment has its own code.
    room = request.get("clean_room_admission")
    if kind := kinds.get("DealCleanRoom"):
        if not room:
            breaks(462, "deal_clean_room_disabled_open_cap_4")
        elif not (room["open_cap_4_enabled"] and room["active_not_withdrawn"]
                  and room["clean_room_id"] == kind["clean_room"]):
            breaks(462, "deal_clean_room_disabled_or_withdrawn")
        elif (request["release_purpose"] != "clean_room_reviewer_valuation"
              or request["recipient"] not in room["admitted_reviewer_principals"]):
            breaks(462, "deal_clean_room_scope_escape")
    if kind := kinds.get("TenantOperatorOnly"):
        at_home = [request.get("recipient_tenant"), request.get("recipient_compartment")] == [
            kind["tenant_id"], kind["compartment"]]
        if public or not at_home:
            breaks(*((460, "twin_calibration_compartment_escape") if kind["compartment"].startswith("TwinCalibration")
                     else (252, "tenant_operator_only_blocked")))
    if b"non_public_competitor_signal" in jcs(request.get("provenance_tags", [])) and not room:
        breaks(701, "non_public_competitor_provenance", guard="Fence")

    # ADR-DATA-03 and ADJ-E1-17: every predicate counts, whatever the others say.
    if "AgencySuppression" in kinds and public:
        breaks(252, "agency_suppression_active")
    if "PiiStripRequired" in kinds and not request.get("pii_stripped_clean"):
        breaks(265, "pii_strip_not_verified")
    if "CaPrc2207g" in kinds:
        totals, known = case.get("totals", []), case.get("known", [])
        if any(len(set(total)) < 3 for total in totals):
            breaks(252, "ca_prc_2207g_below_min_operations")
        totals = case.get("earlier_totals", []) + totals
        if recovered := data_recovered(totals, known):
            plain = any(len(set(total) - set(known)) == 1 for total in totals)
            breaks(252, f"ca_prc_2207g_{'' if plain else 'linear_'}differencing_recovery", " ".join(recovered))
    if "ToarcMunicipal" in kinds and any(cell["client_count"] < 3 or cell["reporting_tonnage_count"] < 2
                                         for cell in request.get("toarc_cells", [])):
        breaks(252, "toarc_municipal_threshold_breach")
    if tables := case.get("earlier_tables", []) + case.get("tables", []):
        if refusal := data_table_refusal(given, tables):
            breaks(252, *refusal)
    return broken


def data_01(load, _digest):
    """GATE-DATA-01, its part on licences and confidentiality (BD-019.02). Each control of the fixture has to break the
    one rule that it names, and every other case none. No second program implements these rules: no oracle."""
    given = load("cases")
    cut = "cut.m0.gate_data_01.v1"
    catalogue = {row["source_id"]: row
                 for row in tomllib.loads((REPO / "registries/sources.toml").read_text())["sources"]}

    def outcome(case):
        """What a cleared case gives, or the code and the words of its refusal."""
        if join := case.get("join"):
            return f"predicates {data_predicates(given, sum(join, []))} in either order"
        if narrow := case.get("narrow"):
            if set(narrow["from"]) - set(narrow["to"]) and "revision" not in narrow:
                return 252, "predicate_narrowing_without_revision", "G-DATA-CONF: predicate_narrowing_without_revision"
            return f"cleared, predicates {data_predicates(given, narrow['to'], narrow['revision'])}"
        if row := case.get("row"):
            # The catalogue has no such field for any source, so a row that has it is not a row (§38.4).
            assert not any(row["says"].split()[0] in each for each in catalogue.values())
            return 252, "strict_sources_toml_decode_failed", "G-DATA-CONF: strict_sources_toml_decode_failed"
        request = given["document"] | case.get("document", {})
        rows = [catalogue[source] for source in request["source_ids"]]
        if race := case.get("race"):
            assert not any(data_broken(given, case | {"totals": [each]}, request, rows) for each in race)
            [(_, _, words)] = data_broken(given, case | {"earlier_totals": race[:1], "totals": race[1:]}, request, rows)
            return f"{given['races']} races: one release admitted, and one refused by {words}"
        if broken := data_broken(given, case, request, rows):
            [refusal] = broken
            return refusal
        cleared = f"cleared, predicates {data_predicates(given, case.get('predicates', []))}"
        if any(row["licence"]["tier"] == "T2OpenAttribution" for row in rows):
            cleared += f", notice {data_notice(given, request, rows)}"
        return cleared

    def step(case):
        gives = outcome(case)
        if isinstance(gives, str):
            assert "refused" not in case, (case["name"], gives)
            return external_step(cut, case["name"], gives)
        code, because, words = gives
        assert {"code": code, "because": because} == case.get("refused"), (case["name"], gives)
        return external_step(cut, case["name"], words, f"FQUARRY-REF-{code}")

    return {
        "gate": "GATE-DATA-01",
        "scope": "bd-019.02-gate-data-01-m0",
        "roster_id": "bd-019.02.verify-bundle.v2",
        "cut": cut,
        "mode": "gate-data-01-m0-v1",
        "entrypoint": "external_binary",
        "oracles": [],
        "fixtures": ["cases"],
        "sources": {"source-rights": "registries/sources.toml"},
        "steps": list(map(step, given["cases"])),
    }


def data_02(load, _digest):
    """The audit of the Week-1 capture (§38.9): each answer worked out here from the roster, the receipts and what the
    export measured. Only the mirror may read the captured files, so no second program reads them: no oracle."""
    cut, folder = "cut.m0.gate_data_02.v1", "crates/fquarry-verify/fixtures/known_answers/gate-data-02"
    given, run, blobs, terms, audit = map(load, ("cases", "run", "blobs", "terms", "audit"))
    sources = {"receipts": f"{folder}/receipts.jsonl", "roster": "registries/m0_week1_mirror.toml",
               "exporter": "tests/e2e/lib/capture_evidence.py",
               "first-capture-log": "tests/e2e/logs/bd-018.01.loopback.smoke.jsonl"}

    def sha256(path_or_line):
        raw = path_or_line if isinstance(path_or_line, bytes) else (REPO / path_or_line).read_bytes()
        return hashlib.sha256(raw).hexdigest()

    entries = tomllib.loads((REPO / sources["roster"]).read_text())["sources"]
    lines = (REPO / sources["receipts"]).read_bytes().splitlines()
    names, span = [entry["source_id"] for entry in entries], run["span"]
    assert sha256(sources["roster"]) == given["frozen_roster"] == span["roster_digest"]
    assert run["receipts"] == [
        {"source_id": name, "receipt": sha256(line)} for name, line in zip(names, lines, strict=True)]
    assert len(set(names)) == len(names)

    def endpoint(entry, line):
        receipt = json.loads(line)
        [(status, value)] = receipt["outcome"].items()
        assert receipt["source_id"] == entry["source_id"]
        assert span["started_utc"] <= receipt["attempted_utc"] <= span["ended_utc"]
        found = {"status": status, "http": receipt["http_status"], "receipt": sha256(line)}
        if status == "Unavailable":
            assert list(value) == ["reason"] and entry["source_id"] not in terms
            return found | {"reason": value["reason"], "lane": "held"}
        kept, page = value.get("archive", value), terms[entry["source_id"]]
        original = entry["archive_for_url"] if "archive" in value else entry["canonical_url"]
        assert (receipt["requested_url"], kept["retrieved_url"]) == (original, entry["canonical_url"])
        assert (page["terms_url"], page["terms_sha256"]) == (entry["terms_url"], kept["terms_sha256"])
        assert page["captured_utc"] <= kept["retrieved_utc"] and receipt["http_status"] == page["http_status"] == 200
        for digest, size in ((kept["content_sha256"], kept["raw_bytes"]), (page["terms_sha256"], page["raw_bytes"])):
            assert blobs[digest] == {"bytes": size, "sha256": digest}, entry["source_id"]
        if "archive" in value:
            found["original_failure"] = value["original_failure"]
        return found | {"bytes": kept["raw_bytes"], "content": kept["content_sha256"], "terms": kept["terms_sha256"],
                        "canary": kept["canary_receipt"], "schema": kept["schema_receipt"]}

    rows = {entry["source_id"]: endpoint(entry, line) for entry, line in zip(entries, lines, strict=True)}
    usable, held = ([name for name, row in rows.items() if field in row] for field in ("content", "lane"))

    def those(field, value):
        return [name for name, row in rows.items() if row.get(field) == value]

    def share(part):
        return {"num": str(len(part)), "den": str(len(rows))}

    # The mirror's own audit has to say the same, with a figure for the attempts and another for the usable files.
    counts = {"attempt_coverage_numerator": rows, "usable_vintage_numerator": usable, "unavailable_count": held,
              "live_count": those("status", "Live"), "admitted_reverified_count": usable,
              "archived_substitute_count": those("status", "ArchivedSubstitute")}
    assert {name: audit[name] for name in counts} == {name: len(part) for name, part in counts.items()}
    assert (audit["pending_targets"], audit["findings"], audit["verdict"]) == (held, [], "PassSelfVerified")

    whole = {
        "roster": {"digest": given["frozen_roster"], "entries": len(entries)},
        "run": {"digest": sha256(f"{folder}/run.json"), "sequence": run["sequence"], "receipts": len(lines)},
        "coverage": {"attempted": share(rows), "usable": share(usable)},
        "outcomes": {"live": len(those("status", "Live")),
                     "archived_substitute": those("status", "ArchivedSubstitute"),
                     "timeout": those("reason", "Timeout"), "soft_failure": those("reason", "SoftError")},
        "held": [[name, rows[name]["reason"]] for name in held],
        "status-table": blake3(jcs([[name, row["status"], row["receipt"]] for name, row in rows.items()])),
    }
    assert all(whole["outcomes"].values())

    # The chain of runs as the mirror writes it: one line, no spaces, the fields in this order.
    chain, at, runs = given["chain"], dict(zip(names, lines)), []
    assert [entry["source_id"] for entry in tomllib.loads(chain["roster"])["sources"]] == chain["sources"]
    for number, (start, end) in enumerate(chain["spans"], 1):
        span_of_run = {"kind": "Run", "roster_digest": sha256(chain["roster"].encode()), "started_utc": start,
                       "ended_utc": end}
        manifest = {"schema": run["schema"], "sequence": number, "previous": runs[-1] if runs else None,
                    "span": span_of_run,
                    "receipts": [{"source_id": name, "receipt": sha256(at[name])} for name in chain["sources"]]}
        runs.append(sha256(json.dumps(manifest, separators=(",", ":")).encode()))
    chained = {"receipts": len(runs) * len(chain["sources"]), "runs": runs}
    first = at[chain["sources"][0]]

    def broken(each):
        return each["refused"].replace("@", sha256(first)).replace("#", sha256(first + b" "))

    sec = given["sec"]
    paced = {"requests": sec["processes"] * sec["workers"] * sec["each"], "processes": sec["processes"]}
    made, read = (partial(external_step, cut, world=world) for world in ("Sim", "Reality"))
    return {
        "gate": "GATE-DATA-02",
        "scope": "bd-018-gate-data-02-m0",
        "roster_id": "bd-018.verify-bundle.v1",
        "cut": cut,
        "mode": "gate-data-02-m0-v1",
        "entrypoint": "external_binary",
        "oracles": [],
        "fixtures": ["cases", "run", "blobs", "terms", "audit"],
        "sources": sources,
        "runner_inputs": ["fquarry-mirror-build"],
        "provenance": dict.fromkeys(["run", "blobs", "terms", "audit", "receipts"], "pinned_empirical"),
        "steps": [
            read("complete", "Accepted"),
            *(read(name, jcs(found).decode()) for name, found in whole.items()),
            made("sec-budget", jcs(paced).decode()),
            made("sec-without-budget", "more_than_the_budget", "FQUARRY-REF-255"),
            *(made(each["name"], each["kind"], each.get("refused")) for each in given["stand_ins"]),
            made("run-chain", jcs(chained).decode()),
            *(made(each["name"], broken(each), "FQUARRY-REF-267") for each in chain["changed"]),
            *(made(each["name"], each["refused"][1], each["refused"][0]) for each in given["altered"]),
            *(read(name, jcs(row).decode()) for name, row in rows.items()),
        ],
    }


# gate-data-03-readers: what the rows that its fixture makes up say, read here without the builder of the files.
def reader_counts(rows, tons, excluded=0, withheld=0):
    return {"rows": rows, "excluded": excluded, "quarantined": 0, "dropped": 0, "tons": str(tons), "withheld": withheld}


def reader_text(header, lines):
    """MSHA's rows. Only the outer quotes of a cell are its own, and the last cell holds the tons."""
    cells = [cell for line in lines for cell in line.split("|")]
    file = "".join(f"{line}\r\n" for line in [header, *lines]).encode("latin-1")
    return reader_counts(len(lines), sum(int(line.split("|")[-1]) for line in lines)) | {"quoting": {
        "cells_with_inner_quotes": sum('"' in cell[1:-1] for cell in cells if cell.startswith('"')),
        "rejoined_sha256": hashlib.sha256(file).hexdigest(),
    }}


def reader_sheet(rows):
    """One table under each row of headings, each ended by a formula with the total that it printed."""
    tables, sums = [], []
    for number, row in sorted((int(number), row) for number, row in rows.items()):
        match row:
            case ["Company", *_]:
                tables.append({"header_row": number, "data_rows": 0})
                sums.append(0)
            case [_, _, {"sum": added, "printed": printed}]:
                tables[-1] |= {"row_sum": str(sums[-1]), "subtotal": {
                    "row": number, "printed": str(printed), "difference": str(sums[-1] - printed),
                    "formula_rows": added}}
            case [_, _, int(tons)]:
                tables[-1]["data_rows"] += 1
                sums[-1] += tons
    return reader_counts(sum(table["data_rows"] for table in tables), sum(sums)) | {"tables": tables}


def reader_columns(names, rows):
    """How many cells of each column hold something, are withheld (`W`) or have no figure (`-`)."""
    return [{"column": name, "printed": len(cells) - cells.count("W") - cells.count("-"),
             "withheld": cells.count("W"), "no_figure": cells.count("-")} for name, cells in zip(names, zip(*rows))]


def reader_page(page, extractor):
    """A page of figures whose last column adds up each row and whose last row adds up each column. With a withheld
    figure on the page no line shows a difference, and a line that holds one is not added up."""
    names = ["MINERAL", "FIRST", "SECOND", "THIRD", "TONS"]
    figures = [[None if cell == "W" else int(cell.replace(",", "")) for cell in cells] for _, *cells in page]
    withheld = sum(row.count(None) for row in figures)
    total = page[-1][0] == "Total"
    body = page[:-1] if total else page
    lines, wrong = [], []
    if total:
        added = [({"row": number}, row) for number, row in enumerate(figures, 1)]
        added += [({"column": name}, list(cells)) for name, cells in zip(names[1:], zip(*figures))]
        for place, (*cells, printed) in added:
            line = {"line": place, "printed_total": str(printed)}
            if None in cells:
                lines.append(line | {"verdict": "suppressed_in_margin"})
                continue
            difference = sum(cells) - printed
            wrong += [place] if difference else []
            lines.append(line | {"verdict": "mismatch" if difference else "match", "allowance": "0"}
                         | ({} if withheld else {"difference": str(difference)}))
    margins = {"evidence": "no_margin_evidence" if not total else "partial" if withheld else "crossed", "lines": lines}
    if wrong:
        [row, column] = wrong
        return {"refused_margins": margins | {"suspect": row | column}}
    return reader_counts(len(body), sum(row[-1] for row in figures[:len(body)]), int(total), withheld) | {
        "extractor": extractor, "rows_per_page": [len(page)], "words_left_out": 0,
        "columns": reader_columns(names, body), "margins": margins}


def reader_catalog(pages, extractor):
    """Pages of ratings. The names stay behind, with the word `Pit` below each. Nothing here is a mass."""
    rows = [row for page in pages for row in page]
    return reader_counts(len(rows), 0) | {
        "extractor": extractor, "rows_per_page": list(map(len, pages)),
        "words_left_out": sum(len(name.split()) + 1 for name, *_ in rows),
        "columns": reader_columns(["PRODUCER_CODE", "MATERIAL_CODE", "RSLA"], [cells for _, *cells in rows]),
        "margins": {"evidence": "no_margin_evidence", "lines": []}}


def reader_document(text, selection):
    """The rows at an RFC 6901 pointer, or nothing. An ArcGIS answer gives its rows only together with the flag that
    says whether the server had more, and only if it did not."""
    at = json.loads(text)
    for token in selection["pointer"].split("/")[1:]:
        key = token.replace("~1", "/").replace("~0", "~")
        at = at[int(key)] if isinstance(at, list) else at.get(key)
        if at is None:
            return None
    if selection["shape"] == "arcgis_feature_set":
        if isinstance(at, list) or at["exceededTransferLimit"]:
            return None
        at = [feature["attributes"] for feature in at["features"]]
    [tons] = [column["field"] for column in selection["columns"] if column["output_header"] == "SOURCE_TONS"]
    return reader_counts(len(at), sum(row[tons] for row in at))


def reader_moves(room, start, end):
    """The most that can go from `start` to `end`, where `room` limits each (from, to). `None` is no limit."""
    moved = 0
    while True:
        before, queue = {start: None}, [start]
        for at in queue:
            for (left, right), limit in room.items():
                if left == at and right not in before and limit != 0:
                    before[right] = at
                    queue.append(right)
        if end not in before:
            return moved
        way, at = [], end
        while before[at] is not None:
            way.append((before[at], at))
            at = before[at]
        # Every way passes a cell that only falls to zero, so one of its limits is a number.
        step = min(room[each] for each in way if room[each] is not None)
        for left, right in way:
            if room[left, right] is not None:
                room[left, right] -= step
            if room.get((right, left), 0) is not None:
                room[right, left] = room.get((right, left), 0) + step
        moved += step


def reader_exposure(values, withheld):
    """What the totals and the printed cells say about each withheld one. A withheld cell falls only if others of its
    row rise, others of their columns fall, and so on until one of its own column rises. To rise, it goes the other
    way round."""
    found = {"exact": [], "narrow": [], "wide": 0}
    for row, column in withheld:
        others = [each for each in withheld if each != [row, column]]
        value = values[row][column]
        start, end = ("row", row), ("column", column)
        falls = {side: limit for r, c in others for side, limit in
                 (((("row", r), ("column", c)), None), ((("column", c), ("row", r)), values[r][c]))}
        rises = {side: limit for r, c in others for side, limit in
                 (((("row", r), ("column", c)), values[r][c]), ((("column", c), ("row", r)), None))}
        low, high = value - min(value, reader_moves(falls, start, end)), value + reader_moves(rises, start, end)
        if low == high:
            found["exact"].append([row, column])
        elif low * 5 >= high * 4:
            found["narrow"].append([row, column])
        else:
            found["wide"] += 1
    return found


def reader_claim(pages, words):
    """One claim over a captured table: its value, its unit, what it counts, and what it left out."""
    claim, _capture, place, _period = words.split()
    source = next(source for source in pages if claim.startswith(f"{source}."))
    if source == "msha.mines":
        header, *rows = [line.split("|") for line in pages[source]]
        mines = [dict(zip(header, row)) for row in rows]
        used = [mine for mine in mines if mine["CURRENT_MINE_STATUS"] in ("Active", "Intermittent")
                and mine["PRIMARY_CANVASS"] in ("Stone", "SandAndGravel") and place in ("US", mine["STATE"])]
        codes = [mine["PRIMARY_SIC_CD"] for mine in used]
        return {"value": len({mine["MINE_ID"] for mine in used}), "unit": "count", "counted": "mine_id",
                "excluded": len(mines) - len(used), "by": {code: str(codes.count(code)) for code in codes}}
    _header, *rows = pages[source]
    if claim.endswith(".permits"):
        return {"value": len({row[1] for row in rows}), "unit": "count", "counted": "permit", "excluded": 0, "by": None}
    return {"value": sum(row[-1] for row in rows), "unit": "source_ton_unverified", "counted": None, "excluded": 0,
            "by": None}


def corpus_rows(text, dialect):
    """What becomes of the lines of a made-up file (§38.4, INV-DATA-4), and the code that refuses it, if one does."""
    header, *lines = [line.split(",") for line in text.splitlines()]
    rows = [dict(zip(header, line)) for line in lines if len(line) == len(header)]
    # A subtotal has no permit and says what it is. The word "Total" in a name makes none.
    totals = [row for row in rows if row.get("PERMIT_ID") == "" and row["ROW_KIND"] == "SUBTOTAL"]
    kept = [row for row in rows if row not in totals]
    twins = Counter((row["PRODUCTION_TONS"], row["HOURS"], row["MINERAL"]) for row in kept if "HOURS" in row)
    contacts = set(header) & set(dialect["pii_drop_columns"])
    private = {part.lower() for row in rows for name in contacts for part in re.findall(r"\w{3,}", row[name])}
    left = " ".join(row[name] for row in rows for name in header if name not in contacts).lower()
    zero = any(row.get("STATUS_FLAG") == "SUPPRESSED" and row["TONS"] == "0" for row in rows)
    personal = any(part in left for part in private)
    tons = [cell for row in kept for name, cell in row.items() if name.endswith("TONS") and cell.isdigit()]
    return {
        "rows": len(kept), "excluded": len(totals), "quarantined": len(lines) - len(rows), "dropped": 0,
        "subtotals": len(totals), "twins": sum(each for each in twins.values() if each > 1), "personal": 0,
        "tons": str(sum(map(int, tons))), "unit": dialect["unit_native"],
        "withheld": sum(cell in dialect["suppression_tokens"] for row in rows for cell in row.values()),
    }, "FQUARRY-REF-254" if zero else "FQUARRY-REF-265" if personal else None


def corpus_split_holds(split):
    """Whether one set of measurements may validate the other (§38.9, KA-AGG-33)."""
    nodes = {node["field"]: node for node in split["lineage_graph"]}
    edges = {name: [(edge["target"], edge["role"]) for edge in node.get("edges", [])] for name, node in nodes.items()}

    def ancestry(names, roles):
        found, queue = set(), list(names)
        while queue:
            name = queue.pop()
            if name not in found:
                found.add(name)
                queue += [target for target, role in edges[name] if role in roles]
        return found

    made_from = {"ExactArithmeticDependency", "EstimatorInput"}
    shares = {"SharedMeasurementError", "SharedSamplingUnit", "CommonPhysicalDriver", "MetadataOnly"}
    left, right = split["calibration_nodes"], split["holdout_nodes"]
    purpose = split["purpose"]
    if not all(nodes[name]["ancestry_complete"] for name in ancestry(left + right, made_from | shares)):
        return False
    if purpose["purpose"] == "witnessed_residual":
        # Of Y = X + Z only Z is scored, and X is what the model had seen.
        witness = nodes[right[0]]["residual_witness"]
        assert set(edges[right[0]]) == {(witness[name], "ExactArithmeticDependency") for name in
                                        ("observed_component_node", "independent_residual_node")}
        right = [witness["independent_residual_node"]]
    left, right = ancestry(left, made_from), ancestry(right, made_from)
    if left & right:
        return False
    between = {role for here, there in ((left, right), (right, left))
               for name in here for target, role in edges[name] if target in there}
    one_group = {nodes[name]["measurement_group"] for name in left} & {
        nodes[name]["measurement_group"] for name in right}
    if "SharedSamplingUnit" in between:
        return False
    if "CommonPhysicalDriver" in between and not purpose.get("contract_id"):
        return False
    if one_group or "SharedMeasurementError" in between:
        return bool(one_group) and purpose.get("covariance_carried") is True
    return True


def corpus_split(split):
    """What a proved split says, with the digest that `fquarry-ingest`'s CONTRACT.md defines ("Split proofs")."""
    purpose, sides = split["purpose"], (sorted(split["calibration_nodes"]), sorted(split["holdout_nodes"]))
    proof = {"split_id": split["split_id"], "calibration_nodes": sides[0], "holdout_nodes": sides[1],
             "purpose": purpose, "residual_score": None}
    found = {"promoted": True, "calibration": len(sides[0]), "holdout": len(sides[1])}
    if purpose["purpose"] == "witnessed_residual":
        x, z, predicted = (int(purpose[name]) for name in ("x_observed", "z_actual", "z_hat"))
        error = abs(z - predicted)
        found["score"] = {
            "abs_error_num": str(error), "residual_den": str(z), "full_y_den": str(x + z),
            "residual_error_bps": int(Fraction(error, z) * 10000),
            "full_y_understated_bps": int(Fraction(error, x + z) * 10000)}
        [witness] = [node["residual_witness"] for node in split["lineage_graph"] if "residual_witness" in node]
        proof |= {"residual_score": found["score"], "residual_witness": witness}
    return found | {"proof": hashlib.sha256(jcs(proof)).hexdigest()}


def data_03(load, _digest):
    """The M0 exit of the corpus (BD-019.03): made-up files and splits, and the manifest of the captured sources, which
    the script builds on the mirror's host. No second program implements these rules: no oracle."""
    given = load("cases")
    cut, made, captured = "cut.m0.gate_data_03.v1", given["made"], given["captured"]
    pages, contents = made["pages"], {case["name"]: case.get("made", {}) for case in given["cases"]}
    registry = tomllib.loads((REPO / "registries/dialects.toml").read_text())["dialects"]
    dialects = {row["dialect_id"]: row for row in registry}
    independent = {"purpose": "independent_physical_validation"}
    _header, *permits = pages["pa.dep_im"]
    twins = Counter(tuple(row[2:]) for row in permits)
    report = {"source_id": "pa.dep_im", "dialect_id": "pa_dep_im_xlsx_v1", "rows_in": len(permits),
              "rows_accepted": len(permits), "rows_quarantined": 0, "rows_excluded": 0, "rows_dropped": 0,
              "structural_subtotals_tagged": 0, "pii_tokens_detected": 0,
              "duplicate_candidates_flagged": sum(each for each in twins.values() if each > 1)}
    sealed = {name: row["receipt"] for name, row in captured["sources"].items()}
    assert len(sealed) == len(set(sealed.values())) == 10
    assert all(name in dialects[row["dialect"]]["source_ids"] for name, row in captured["sources"].items())
    corpus = {"sources": len(sealed), "synthetic": False,
              "withheld": sum(row.get("withheld", 0) for row in captured["sources"].values()),
              "proof": corpus_split({"split_id": "mvc-0", "purpose": independent, "lineage_graph": [],
                                     "calibration_nodes": captured["split"]["calibration"],
                                     "holdout_nodes": captured["split"]["holdout"]})["proof"]}

    def report_refused(text):
        """The code that refuses a report. One digest seals all its counts."""
        said = json.loads(text)
        seal = said.pop("quarantine_sha256")
        conserved = said["rows_in"] == sum(said[f"rows_{name}"] for name in ("accepted", "quarantined", "excluded"))
        if not conserved or said["rows_dropped"] or seal != hashlib.sha256(jcs(said)).hexdigest():
            return "FQUARRY-REF-261"
        if said["pii_tokens_detected"]:
            return "FQUARRY-REF-265"
        assert said == report
        return None

    def says(case, code):
        """What the answer shows besides the reason of a refusal, after a check that `code` is the one to expect."""
        name, content = case["name"], contents[case["name"]]
        shows = case.get("shows") or given["asks"][case["ask"]]["shows"]
        words = (case.get("words") or given["asks"][case["ask"]]["words"]).split()
        source = words[words.index("--source") + 1] if "--source" in words else None
        changes = case.get("change", {}).get("set", {})
        if "values" in content:
            found = reader_exposure(content["values"], content["withheld"])
            assert found["exact"] == content["withheld"] and code == "FQUARRY-REF-252", name
            assert case["hidden"] == [str(content["values"][row][column]) for row, column in content["withheld"]], name
            return found
        if shows == "split":
            split = json.loads(contents[case["change"]["copy"].removesuffix(".json")]["json"] if changes
                               else content["json"])
            split |= {place[1:]: value for place, value in changes.items()}
            assert code == (None if corpus_split_holds(split) else "FQUARRY-REF-270"), name
            return {} if code else corpus_split(split)
        if "/lineage_graph" in changes:
            nodes = [[node["field"]] for node in changes["/lineage_graph"]]
            sides = {"calibration_nodes": nodes[0], "holdout_nodes": sum(nodes[1:], [])}
            split = {"purpose": independent, "lineage_graph": changes["/lineage_graph"]} | sides
            assert code == "FQUARRY-REF-270" and not corpus_split_holds(split), name
        if shows == "quarantine":
            dialect = dialects.get(words[words.index("--dialect") + 1])
            if not dialect:
                assert code == "FQUARRY-REF-260", name
                return {}
            if words[words.index("--file") + 1].removeprefix("%/") in pages:
                assert "--worker-bin" not in words and code == "FQUARRY-REF-531", name
                return {}
            text = contents[case.get("file", name)]["text"]
            found, refused = corpus_rows(text, dialect)
            assert refused == code and dialect["dialect_id"] in {
                row["dialect_id"] for row in registry if source in row["source_ids"]}, name
            return {} if code else found
        if shows == "build" and "json" in content:
            assert report_refused(content["json"]) == code, name
        if code:
            return {}
        match shows:
            case "dialects":
                found = [row["dialect_id"] for row in registry if source in row["source_ids"]]
                return {"count": len(found), "dialects": found}
            case "capture":
                return {"source": source, "status": "Live",
                        "terms": hashlib.sha256(pages["terms"].encode()).hexdigest()}
            case "adopt":
                return {"source": source, "origin": "SyntheticFixture", "rows": len(pages[source]) - 1, "dropped": 0,
                        "twins": report["duplicate_candidates_flagged"] if source == report["source_id"] else 0}
            case "stage":
                return {"staged": sorted(set(pages) - {"terms"}), "synthetic": True}
            case "build":
                return {"sources": len(pages) - 1, "synthetic": True}
            case "verify":  # a file and its terms for each source
                return {"sources": len(pages) - 1, "files": 2 * (len(pages) - 1), "changed_manifest_found": True,
                        "changed_file_found": True, "missing_file_found": True}
            case "audit":
                return corpus
        raise AssertionError(name)

    def step(case):
        code, *reason = case.get("refused", [None])
        found = says(case, code) | {"reason": word for word in reason}
        # Only what reads the captured manifest as it is speaks of the real corpus.
        real = case.get("file") == "captured" or "%/captured.json" in case.get("words", "")
        return external_step(cut, case["name"], jcs(found).decode(), code, world="Reality" if real else "Sim")

    return {
        "gate": "GATE-DATA-03",
        "scope": "bd-019-gate-data-03-m0",
        "roster_id": "bd-019.03.verify-bundle.v1",
        "cut": cut,
        "mode": "gate-data-03-m0-v1",
        "entrypoint": "external_binary",
        "oracles": [],
        "fixtures": ["cases"],
        "sources": {"dialects": "registries/dialects.toml", "file-builder": "tests/e2e/lib/reader_files.py",
                    "mirror-roster": "registries/m0_week1_mirror.toml", "source-registry": "registries/sources.toml"},
        # `evidence` names the made-up files and the captured manifest. With invented files among them it is a control
        # as a whole. The builds are those of the shipped programs, as in `data_03_readers`.
        "runner_inputs": ["evidence", "fquarry-build", "fquarry-ingest-build", "fquarry-mirror-build",
                          "range-audit-build"],
        "provenance": {"evidence": "protocol_control"},
        "steps": list(map(step, given["cases"])),
    }


def data_01_suite(load, _digest):
    """GATE-DATA-01 (§38.9), all of it: every row of Appendix F.4 whose gate column names it, with the cases of
    BD-019.02 and BD-019.03 that test the row, and a count by guard. A case comes to what the derivation of its own
    battery says; only the cut differs. No second program implements these rules: no oracle."""
    rows, cut = load("controls")["rows"], "cut.m0.gate_data_01_suite.v1"

    def battery(gate, derive):
        return derive(lambda name: tomllib.loads((HERE / gate / f"{name}.toml").read_text()), None)

    licences, corpus = battery("gate-data-01", data_01), battery("gate-data-03", data_03)
    cases = {step.name: step for step in licences["steps"] + corpus["steps"]}
    assert len(cases) == len(licences["steps"]) + len(corpus["steps"]), "a case belongs to one battery"
    controls = [name for row in rows for name in row["clears"] + row["refuses"]]
    assert len(controls) == len(set(controls)) and {step.name for step in licences["steps"]} <= set(controls)

    # The rows are those of the plan. FQUARRY-REF-255 belongs to GATE-DATA-02.
    plan = (REPO / "COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md").read_text()
    section = plan.split("\n### F.4 ")[1].split("\n## ")[0]
    table = [line.split(" | ") for line in section.splitlines() if line[:2] == "| "]
    assert [(row["guards"], row["refusals"]) for row in rows] == [
        (re.findall("`([^`]+)`", guards),
         sorted(f"FQUARRY-REF-{code}" for code in re.findall(r"`(?:FQUARRY-REF-)?(\d+)`", codes) if code != "255"))
        for _, guards, codes, gates, _ in table if "`GATE-DATA-01`" in gates]

    def count(row):
        codes, cleared = Counter(cases[name].refusal for name in row["refuses"]), len(row["clears"])
        assert sorted(codes) == row["refusals"] and cleared, row["name"]
        assert not any(cases[name].exit_code for name in row["clears"]), row["name"]
        refused, by_code = len(row["refuses"]), ", ".join(f"{code} {codes[code]}" for code in sorted(codes))
        return (f"{row['name']} ({', '.join(row['guards'])}): {cleared} of {cleared} cleared, "
                f"{refused} of {refused} refused, {by_code}")

    ends = {name: [row["name"], cases[name].exit_code, cases[name].refusal]
            for row in rows for name in row["clears"] + row["refuses"]}
    return corpus | {
        "gate": "GATE-DATA-01",
        "scope": "bd-019-gate-data-01-m0",
        "roster_id": "bd-019.gate-data-01.v1",
        "cut": cut,
        "mode": "gate-data-01-suite-m0-v1",
        "fixtures": ["controls"],
        "sources": corpus["sources"] | {
            f"cases-{gate}": f"crates/fquarry-verify/fixtures/known_answers/{gate}/cases.toml"
            for gate in ("gate-data-01", "gate-data-03")},
        "steps": [
            *(Step(name, cases[name].output | {"cut": cut}, cases[name].exit_code, cases[name].refusal,
                   cases[name].world) for name in controls),
            external_step(cut, "by-guard", f"{'; '.join(map(count, rows))}; {len(ends)} controls {blake3(jcs(ends))}"),
        ],
    }


def data_03_readers(load, _digest):
    """How the shipped programs read, check, keep and refuse the files of BD-019.04 to .09. The rows are made up, so
    this is no exit of GATE-DATA-03. No second program implements these rules: no oracle."""
    given = load("cases")
    cut, made = "cut.m0.gate_data_03_readers.v1", given["made"]
    pages = made["pages"]
    pin = tomllib.loads((REPO / "registries/dialects.toml").read_text())["pdf_extractor"]
    extractor = {name: pin[name] for name in ("version", "program_sha256", "library_sha256")}
    # §38.8. The first ten are the Week-1 mirror, of whose group `net.ntad_usace` MVC-0 takes two sources, and the last
    # holds the three sources that Week 1 does not capture.
    groups = ["msha.core", "usgs.mis_ts", "pa.dep_im", "va.dmm_prod", "ok.dom_prod", "txdot.rsqc", "dot.lettings",
              "bls.eia_macro", "sec.edgar_agg", "doj_ftc.cis", "mvc0.non_week1"]
    members = {row["source_id"] for row in tomllib.loads((REPO / "registries/sources.toml").read_text())["sources"]
               if row["display_group"] in groups or row["source_id"] in ("tceq.apo", "nc.deq_dot")}
    kept, adopted = set(), set()

    def adoption(source):
        """An adoption writes its record, the file, its rows and its terms, as far as the store does not have them."""
        files = {("record", source), ("file", source), ("rows", source), ("terms", pages["terms"])}
        new = files - kept
        kept.update(files)
        adopted.add(source)
        return {"source": source, "origin": "SyntheticFixture", "files_written": len(new),
                "rows": len(pages[source]) - 1, "excluded": 0, "quarantined": 0, "dropped": 0}

    def claims(query):
        each = [reader_claim(pages, words) for words in query["claims"]]
        found = {"values": [str(claim["value"]) for claim in each], "units": [claim["unit"] for claim in each],
                 "counted": [claim["counted"] for claim in each], "excluded": [claim["excluded"] for claim in each],
                 "by": [claim["by"] for claim in each], "synthetic": [True] * len(each)}
        if query.get("operation") == "ratio":
            ratio = Fraction(each[0]["value"], each[1]["value"])
            found["result"] = {"num": str(ratio.numerator), "den": str(ratio.denominator)}
        return {name: value for name, value in found.items() if value != [None] * len(each)}

    def says(case):
        """What the answer shows besides the reason of a refusal."""
        name, content = case["name"], case.get("made", {})
        words = case.get("words", "").split()
        source = words[words.index("--source") + 1] if "--source" in words else None
        shows = case.get("shows") or given["asks"][case["ask"]]["shows"]
        if "values" in content:
            found = reader_exposure(content["values"], content["withheld"])
            assert bool(found["exact"] or found["narrow"]) == ("refused" in case), name
            hidden = {str(content["values"][row][column]) for row, column in content["withheld"]}
            assert hidden == set(case["hidden"]), name
            return found
        if "page" in content and "heading" not in content:
            found = reader_page(content["page"], extractor)
            assert ("refused_margins" in found) == ("refused" in case), name
            for _, *cells, total in content["page"]:
                if "W" in cells:
                    figures = [int(cell.replace(",", "")) for cell in [total, *cells] if cell != "W"]
                    away = figures[0] - sum(figures[1:])
                    assert case["hidden"] == [str(away), f"{away:,}"], name
            return found
        if selection := made["selections"].get(f"{name}.table"):
            found = reader_document(content["json"], made["selections"].get(selection.get("like"), {}) | selection)
            assert (found is None) == ("refused" in case), name
            return found or {}
        if name == "unavailable":
            return {"source": source, "status": "Unavailable", "http": 503}
        if "refused" in case:
            return {}
        match content:
            case {"catalog": catalog}:
                return reader_catalog(catalog, extractor)
            case {"rows": dict(rows)}:
                return reader_sheet(made["counties"] | rows)
            case {"rows": rows}:
                return reader_text(made["mine_header"], rows)
            case {"json": text} if name == "flow-sheet":
                # What the crusher takes is the feed and the return, and the return is not less than nothing.
                [[_, _, most], _], [_, feed, _] = (json.loads(text)[key] for key in ("hidden", "balance"))
                return {"ranges": [[feed, most], [0, most - feed]]}
            case {"json": text} if name == "meters":
                # Two nodes with an unmetered flow between them balance only together. A meter is checked if it stands
                # between two nodes that are still apart.
                net = json.loads(text)
                joined = list(range(net["nodes"]))
                for left, right in net["hidden"]:
                    joined = [joined[left] if each == joined[right] else each for each in joined]
                return {"checkable": [joined[left] != joined[right] for left, right in net["measured"]]}
        match shows:
            case "capture":
                return {"source": source, "status": "Live", "http": 200,
                        "terms": hashlib.sha256(pages["terms"].encode()).hexdigest()}
            case "adopt":
                return adoption(source)
            case "stage":
                return {"staged": sorted(adopted), "missing": sorted(members - adopted), "not_in_corpus": [],
                        "synthetic": True}
            case "build":
                return {"sources": len(adopted), "synthetic": True}
            case "claims":
                return claims(case["query"])
        raise AssertionError(name)

    def step(case):
        code, *reason = case.get("refused", [None])
        found = says(case) | {"reason": word for word in reason}
        return external_step(cut, case["name"], jcs(found).decode(), code, world="Sim")

    return {
        "gate": "GATE-DATA-03",
        "scope": "bd-019-readers-gate-data-03-m0",
        "roster_id": "bd-019.readers.verify-bundle.v1",
        "cut": cut,
        "mode": "gate-data-03-readers-m0-v1",
        "entrypoint": "external_binary",
        "oracles": [],
        "fixtures": ["cases"],
        "sources": {"dialects": "registries/dialects.toml", "file-builder": "tests/e2e/lib/reader_files.py",
                    "mirror-roster": "registries/m0_week1_mirror.toml", "source-registry": "registries/sources.toml"},
        # `evidence` names the made-up files. The builds are those of the shipped programs. The build manifest measures
        # only the closure of `fquarry`: that the two programs of `ingest/` come from this commit is what their build
        # records say, while their digests are measured.
        "runner_inputs": ["evidence", "fquarry-build", "fquarry-ingest-build", "fquarry-mirror-build",
                          "range-audit-build"],
        "provenance": {"evidence": "protocol_control"},
        "steps": list(map(step, given["cases"])),
    }


# GATE-LIC-01: the message that the owner signs for a workflow, and the rules of G-LIC-RIDER (§38.4, §38.5, App. F.1).
def lic_target(given, key):
    """What the dependency manifest of a workflow says of one target."""
    commit, component, closure, posture, locator = given["targets"][key]
    pin, licence = given["commits"][commit], given["licence"]
    if locator == "github":
        locator = f"https://github.com/Dicklesworthstone/{component}.git"
    return {
        "classification": licence["class"], "closure": closure, "component": component,
        "identity_kind": "release_tag" if "tag" in pin else "inspected_head",
        "license_blake3": licence["blake3"], "license_byte_len": licence["bytes"],
        "license_sha256": licence["sha256"], "pin_commit": pin["id"], "posture": posture,
        "release_tag": pin.get("tag"),
        "source_locator": locator.replace("crates.io#", "registry+https://github.com/rust-lang/crates.io-index#"),
    }


def lic_message(given, name, flow, tag) -> str:
    """The digest of what a key signs to permit a workflow. Lists are sets, so their order does not matter."""
    targets = sorted((lic_target(given, key) for key in flow["targets"]), key=lambda each: (
        each["component"], each["closure"], each["posture"], each["pin_commit"], each["release_tag"] is None))
    parts = {
        "resolved_manifest": {"closure": flow["closure"], "targets": targets, "workflow": name},
        "access_plan": {"access_path": flow["access"], "external_harness_access": False,
                        "network_egress": flow["network"]},
        "artifact_allowlist": {"artifacts": sorted(set(flow["artifacts"]))},
    }
    manifest, access, artifacts = (
        blake3(jcs(body | {"schema": f"fquarry.rider.{part}.v1"})) for part, body in parts.items())
    return data_digest(tag, jcs({
        "access_plan": access, "actors": sorted(set(flow["actors"])), "artifact_allowlist": artifacts,
        "beneficiaries": sorted(set(flow["beneficiaries"])), "licensor_permission": None,
        "resolved_dependency_manifest": manifest, "revocation_epoch": given["epoch"], "schema": "FMT-RIDER-1",
        "validity": {"start_utc": given["valid"]["from"], "end_utc": given["valid"]["until"]}, "workflow": name,
    }))


def lic_restricted(flow) -> bool:
    """Whether somebody else than the owner takes part. A wrapper is what it wraps."""
    access = flow["access"]
    while "inner" in access:
        access = access["inner"]
    people = flow["actors"] + flow["beneficiaries"]
    return (not all(each.startswith("owner:") for each in people)
            or not access["kind"].startswith("local_owner_") or flow.get("harness", False))


def lic_refusal(given, case, flow):
    """The first rule that a case breaks: the workflow against its row, then the signature, then the parties."""
    change, signed = case.get("change", {}), case.get("signed", "owner")
    has = flow | change
    row = has if case.get("row_too") else flow
    permission = case.get("permission", False)

    def differs(*keys):
        plain = [[sorted(set(each[key])) if isinstance(each.get(key), list) else each.get(key) for key in keys]
                 for each in (has, row)]
        return plain[0] != plain[1]

    rules = {
        "workflow_mismatch": differs("workflow"),
        "short_commit_prefix_refused": "commit" in change and len(change["commit"]) != 40,
        "dependency_manifest_mismatch": bool({"without", "commit", "licence_byte"} & change.keys()),
        "actors_mismatch": differs("actors"),
        "beneficiaries_mismatch": differs("beneficiaries"),
        "access_plan_mismatch": differs("access", "harness", "network"),
        "artifact_allowlist_mismatch": differs("artifacts"),
        "outside_validity_window": not given["valid"]["from"] <= has["at"] < given["valid"]["until"],
        "revocation_epoch_mismatch": differs("epoch"),
        "test_trust_root_refused_in_production_mode": signed == "test-as-owner",
        "untrusted_review_key": signed == "other",
        "invalid_review_signature": signed in ("digit", "other-as-owner")
        or signed == "owner" and (row != flow or permission),
        "restricted_party_without_permission": lic_restricted(has),
        "unverified_licensor_permission": permission,
    }
    return next((rule for rule, broken in rules.items() if broken), None)


def lic_01(load, _digest):
    """GATE-LIC-01 (BD-019.01). Each control has to break the rule that it names, and every other case none. No second
    program implements these rules, so this stage has no oracle."""
    given = load("cases")
    cut = "cut.m0.gate_lic_01.v1"
    code = "FQUARRY-REF-269"

    def step(case):
        name = case.get("workflow", "m0.main_build")
        flow = given["workflows"][name] | {"workflow": name, "at": given["at"], "epoch": given["epoch"]}
        because = lic_refusal(given, case, flow)
        assert because == case.get("refused"), (case["name"], because)
        receipts = len(flow.get("receipts", []))
        if because:
            return external_step(cut, case["name"], because + f", {receipts} receipts withdrawn" * bool(receipts), code)
        tag = "fquarry.rider.disposition" + ".ephemeral_test_only" * (case.get("signed") == "test") + ".v1"
        found = f"admitted, message {lic_message(given, name, flow, tag)}" + f", {receipts} receipts kept" * bool(receipts)
        return external_step(cut, case["name"], found)

    def licence(key):
        said = given["commits"][given["targets"][key][0]].get("says", "")
        manifest = ("permissive_no_rider" if said == "MIT" else
                    given["licence"]["class"] if "Rider" in said else "unknown_or_modified_license_bytes")
        return external_step(cut, f"licence-{key}", f"{given['licence']['class']} by LICENSE "
                             f"{given['licence']['sha256']}, {manifest} by Cargo.toml")

    tags = {(row[2], row[1]): given["commits"][row[0]].get("tag") for row in given["targets"].values()}
    locked = []
    for closure, packages in sorted(given["locked"].items()):
        if closure != "suite":
            assert all(package.startswith(tuple(given["locked"]["suite"])) for package in packages), closure
            versions = [f"{package} {tags[closure, component][1:]}" for package, component in sorted(packages.items())]
            locked.append(f"{closure}: {', '.join(versions) or 'none'}")
    registered = f"targets {', '.join(sorted(given['targets']))}; workflows {', '.join(sorted(given['workflows']))}"
    return {
        "gate": "GATE-LIC-01",
        "scope": "bd-019.01-gate-lic-01-m0",
        "roster_id": "bd-019.01.verify-bundle.v2",
        "cut": cut,
        "mode": "gate-lic-01-m0-v1",
        "entrypoint": "external_binary",
        "oracles": [],
        "fixtures": ["cases"],
        "runner_inputs": ["evidence"],
        "steps": [
            *map(licence, sorted(given["targets"])),
            external_step(cut, "registered", registered),
            external_step(cut, "locked-suite-packages", "; ".join(locked)),
            external_step(cut, "stack-lock", "every pin has its licence target"),
            external_step(cut, "neg-stack-lock-without-a-target", "dependency_manifest_mismatch", code),
            *map(step, given["cases"]),
            *(step({"name": f"admit-{name}", "workflow": name}) for name in sorted(given["workflows"])),
            *map(step, given["with_owner"]),
        ],
    }


# GATE-MATDB-01 predicts the packs that FrankenSim's `matdb-pack` has to write, from the compiler's rules at the pin
# (xtask/src/matdb_pack.rs, xtask/src/matdb_pack/constitutive.rs, crates/fs-matdb/src/{lib,pack,cards,model_pack}.rs).
MATDB = "org.frankensim.fs-matdb."
MATDB_PACK = "org.frankensim.xtask.matdb-pack."
# Scale to SI and the exponents of m, kg, s, K, A, mol.
MATDB_UNITS = {
    "%": (1e-2, (0, 0, 0, 0, 0, 0)),
    "K": (1.0, (0, 0, 0, 1, 0, 0)),
    "m": (1.0, (1, 0, 0, 0, 0, 0)),
    "kW*h/Mg": (3600.0, (2, 0, -2, 0, 0, 0)),
}


def matdb_id(domain, payload):
    """A native identity: BLAKE3 key derivation with the domain as its context."""
    return bytes.fromhex(derive_key_hex(domain, payload))


def matdb_parts(*items):
    """The payload of an identity: each item after its length in 64 bits."""
    items = [item.encode() if isinstance(item, str) else item for item in items]
    return b"".join(struct.pack("<Q", len(item)) + item for item in items)


def matdb_text(value):
    return struct.pack("<I", len(value.encode())) + value.encode()


def matdb_list(items):
    return struct.pack("<I", len(items)) + b"".join(items)


def matdb_quantity(dims, kind="dimensional"):
    """The 12 bytes that type a number: its dimensions alone, or an absolute temperature."""
    semantic = {"dimensional": bytes(5), "absolute-temperature": bytes([1, 1, 0, 0, 1])}[kind]
    return struct.pack("<7b", 1, *dims) + semantic


def matdb_receipt(target, number, unit):
    """The conversion of one source number that a pack keeps beside the SI value."""
    scale, dims = MATDB_UNITS[unit]
    literal = matdb_id(MATDB_PACK + "source-literal.v1", matdb_parts(number, unit))
    basis = matdb_text(unit) + matdb_text("SI-six-base[m,kg,s,K,A,mol]")
    return target + literal + struct.pack("<6bdd", *dims, scale, 0.0) + basis + bytes(2)


class MatdbInput:
    """A manifest with its one source file, and the identities that the compiler takes from them before any record."""

    def __init__(self, manifest, source):
        header, *rows = [line.split("\t") for line in manifest.decode().splitlines()]
        one = {row[0]: row[1:] for row in rows}
        self.version = int(header[0].removeprefix("frankensim.matdb-manifest.v"))
        (self.pack_id,), (_, self.terms) = one["pack_id"], one["redistribution"]
        (self.citation,), (self.licence,) = one["citation"], one["license"]
        self.source, _, profile = one["source"]
        self.lines = source.decode().splitlines()[1:]
        self.file = matdb_id(MATDB_PACK + "source-file.v1", source)
        self.properties = {row[1]: row[2] for row in rows if row[0] == "property"}
        self.axes = {row[1]: tuple(row[2:]) for row in rows if row[0] == "axis"}
        envelope = b""
        if self.version >= 2:
            counts = (1, len(self.properties), len(self.axes))
            envelope += matdb_parts(*(struct.pack("<Q", count) for count in counts))
        envelope += matdb_parts(self.pack_id, self.terms, self.citation, self.licence, self.source, profile, source)
        for name, target in sorted(self.properties.items()):
            envelope += matdb_parts(name, target, "dimensional")
        for name, (target, kind) in sorted(self.axes.items()):
            token = kind if kind == "dimensional" else matdb_quantity(MATDB_UNITS["K"][1], kind)
            envelope += matdb_parts(name, target, token)
        self.envelope = matdb_id(f"{MATDB_PACK}source-envelope.v{self.version}", envelope)

    def head(self, magic, schema, compiler):
        names = matdb_text(self.pack_id) + matdb_text(compiler)
        return magic + struct.pack("<I", schema) + names + self.envelope + matdb_text(self.terms)

    def origin(self, label, artifact):
        """The provenance of a record: its bytes in the pack and its part of an identity."""
        source = f"{self.citation} [{label}]"
        encoded = matdb_text(source) + matdb_text(self.licence) + b"\1" + artifact
        return encoded, (source, self.licence, artifact)


def matdb_material(given, compiler):
    """The FSMATPK of constant scalar claims without a stated uncertainty, and their ids in source order."""
    origin, parts = given.origin(f"source:{given.source}", given.file)
    rows = [line.split("\t") for line in given.lines]
    seen, observations = {}, {}
    for line, row in zip(given.lines, rows):
        if row[0] == "observation":
            _, name, specimen, method, caveats = row
            record = matdb_id(MATDB_PACK + "source-record.v1", line.encode())
            payload = matdb_parts(specimen, method, record, caveats, *parts[:2]) + given.file
            seen[name] = one = matdb_id(MATDB + "observation-dataset.v1", payload)
            observations[one] = one + matdb_text(specimen) + matdb_text(method) + record + matdb_text(caveats) + origin
    schema = 3 if given.axes and given.version >= 3 else 1
    ids, claims, receipts = [], {}, {}
    for word, name, *row in rows:
        if word != "scalar":
            continue
        observation, prop, number, unit, policy = row
        if policy != "constant" or ["uncertainty", name, "unstated", *"----"] not in rows:
            raise ValueError(f"{name}: this derivation covers constant values without a stated uncertainty")
        target, observed = given.properties.get(prop, prop), seen[observation]
        scale, dims = MATDB_UNITS[unit]
        value = struct.pack("<d", float(number) * scale)
        bounds, typed = [], []
        payload = matdb_parts(target, struct.pack("<6b", *dims), "scalar", value, struct.pack("<6b", *dims))
        valid = [row[2:] for row in rows if row[:2] == ["validity", name]]
        valid = sorted((*given.axes.get(axis, (axis, None)), *rest) for axis, *rest in valid)
        for axis, kind, low, high, axis_unit in valid:
            axis_scale, axis_dims = MATDB_UNITS[axis_unit]
            ends = [struct.pack("<d", float(end) * axis_scale) for end in (low, high)]
            payload += matdb_parts(axis, *ends)
            token = b"" if kind is None else matdb_quantity(axis_dims, kind)
            typed += [axis, token] if token else []
            flag = b"" if schema < 3 else b"\1" if token else b"\0"
            bounds.append(matdb_text(axis) + b"".join(ends) + flag + token)
        payload += matdb_parts("unstated", "constant-within-validity", observed, *parts)
        if typed:
            payload += matdb_parts(matdb_quantity(dims), struct.pack("<Q", len(typed) // 2), *typed)
        claim = matdb_id(f"{MATDB}property-claim.v{3 if typed else 1}", payload)
        ids.append(claim.hex())
        key = matdb_text(target) + struct.pack("<6b", *dims) + (matdb_quantity(dims) if schema >= 2 else b"")
        claims[claim] = (claim + key + b"\0" + value + struct.pack("<6b", *dims) + matdb_list(bounds) + b"\0\1"
                         + matdb_list([observed]) + origin)
        receipts[0, claim] = matdb_receipt(b"\0" + claim + b"\0", number, unit)
        for axis, _, *ends, axis_unit in valid:
            for side, end in enumerate(ends):
                receipts[2, claim, axis, side] = matdb_receipt(
                    b"\2" + claim + matdb_text(axis) + bytes([side]), end, axis_unit)
    pack = given.head(b"FSMATPK\0", schema, compiler)
    for part in (observations, claims, {}, receipts):  # the empty one: joint statistics
        pack += matdb_list([part[key] for key in sorted(part)])
    return pack, matdb_id(f"{MATDB}normalized-pack.v{schema}", pack).hex(), ids


def matdb_constitutive(given, compiler):
    """The FSMODPK of one model without internal state, one parameter and one validity axis, and its model id."""
    model, parameter, validity = (line.split("\t") for line in given.lines)
    _, name, law, version, state, initial, bounded = model
    if (initial, bounded) != ("zero", "bounded"):
        raise ValueError("this derivation covers one bounded model without internal state")
    origin, parts = given.origin(f"model:{name}", given.envelope)
    _, _, field, number, unit = parameter
    _, _, axis, *ends, axis_unit = validity
    (scale, dims), (axis_scale, _) = MATDB_UNITS[unit], MATDB_UNITS[axis_unit]
    value, dims = struct.pack("<d", float(number) * scale), struct.pack("<6b", *dims)
    bounds = [struct.pack("<d", float(end) * axis_scale) for end in ends]
    version, state = (struct.pack("<I", int(number)) for number in (version, state))
    sources = sorted([given.envelope, given.file])
    payload = matdb_parts(law, version, field, value, dims, state, "zero-internal-state", axis, *bounds, *sources,
                          *parts)
    one = matdb_id(MATDB + "constitutive-model-card.v1", payload)
    card = (one + matdb_text(law) + version + matdb_list([matdb_text(field) + value + dims]) + state + b"\0"
            + matdb_list([matdb_text(axis) + b"".join(bounds)]) + matdb_list(sources) + origin)
    receipts = [matdb_receipt(b"\0" + one + matdb_text(field), number, unit)]
    receipts += [matdb_receipt(b"\1" + one + matdb_text(axis) + bytes([side]), end, axis_unit)
                 for side, end in enumerate(ends)]
    pack = given.head(b"FSMODPK\0", 1, compiler) + matdb_list([card]) + matdb_list(receipts)
    return pack, matdb_id(MATDB + "normalized-model-pack.v1", pack).hex(), one.hex()


def matdb_01(load, _digest):
    """MATDB-01/02, N1–N5, I1 and the mutated controls (§18.8, §37.4, §37.7). The packs are worked out here from the
    four source files, and the readback from the transcribed records; `expected_packs.json` holds the same packs for
    the unit tests of the reader."""
    cut = "cut.m0.gate_matdb_01.v1"
    step = partial(external_step, cut, world="Sim")  # each pack says that its rows are synthetic
    profile, selector, unit, ceiling, parity = (f"FQUARRY-REF-{code}" for code in (873, 872, 204, 210, 233))
    folder = "crates/fquarry-verify/fixtures/known_answers/gate-matdb-01"
    names = {"material": "properties.tsv", "constitutive": "constitutive.tsv"}
    files = {f"{pack}/{name}": (REPO / folder / pack / name).read_bytes()
             for pack, source in names.items() for name in ("manifest.tsv", source)}
    rows, law, expected = load("material_records"), load("constitutive_records"), load("expected_packs")
    material, constitutive = (MatdbInput(files[f"{pack}/manifest.tsv"], files[f"{pack}/{source}"])
                              for pack, source in names.items())
    material, material_digest, claims = matdb_material(material, rows["pack"]["compiler"])
    constitutive, constitutive_digest, model = matdb_constitutive(constitutive, law["pack"]["compiler"])
    numeric = [row for row in rows["records"] if row["claim"]]
    raw, = [row for row in rows["records"] if not row["claim"]]
    index = [{"identity": row["identity"], "property": row["property"], "pack": material_digest, "claim": claim}
             for row, claim in zip(numeric, claims, strict=True)]
    index.sort(key=lambda entry: ([str(value or "") for value in entry["identity"].values()], entry["property"]))
    index = blake3(jcs(index))
    sources = blake3(jcs({name: blake3(source) for name, source in files.items()}))

    def read(record):
        scale, _ = MATDB_UNITS[record["unit"]]
        bits = struct.pack(">d", float(record["reported"]) * scale).hex()
        return f"{record['reported']} {record['unit']} = {bits}"

    scoped = [f"{row['identity']['agency_catalog_program']} {row['reported']}"
              + " *" * row["identity"]["project_testing_flagged"] for row in numeric]
    controls = [
        step("neg-profile-version", "unsupported_manifest_profile", profile),
        step("neg-profile-mixed", "mixed_source_profiles", profile),
        step("neg-wrong-program", "Refused", selector),
        step("neg-missing-selector", "Refused", selector),
        step("neg-numeric-cote", f"raw {raw['reported']}", unit),
        step("neg-validated-promotion", "Estimated", ceiling),
        step("neg-swapped-claims", "both readbacks refused", selector),
        step("neg-duplicate-key", "Refused", selector),
        step("neg-ambiguous-key", "Refused", selector),
        step("neg-dangling-claim", "Refused", selector),
        step("neg-redistribution", "redistribution_refused", profile),
        step("neg-digest-prefix", "Refused", parity),
        step("neg-altered-pack", "Refused", parity),
    ]
    return {
        "gate": "GATE-MATDB-01",
        "scope": "bd-021.08-gate-matdb-01-m0",
        "roster_id": "bd-021.08.verify-bundle.v1",
        "cut": cut,
        "mode": "gate-matdb-01-m0-v1",
        "entrypoint": "external_binary",
        "oracles": [Derivation([
            (f"{name} pack", digest, matdb_id(domain, bytes.fromhex(expected[name])).hex())
            for name, digest, domain in (
                ("material", material_digest, MATDB + "normalized-pack.v3"),
                ("constitutive", constitutive_digest, MATDB + "normalized-model-pack.v1"),
            )
        ])],
        "fixtures": ["material_records", "constitutive_records", "expected_packs"],
        "sources": {f"source-{name.replace('/', '-').removesuffix('.tsv')}": f"{folder}/{name}" for name in files}
        | {"licence": "LICENSE", "pins": "crates/fquarry-verify/fixtures/known_answers/gate-verify-03/pins.toml"},
        "runner_inputs": ["frankensim-build"],
        "controls": [step.name for step in controls],
        "steps": [
            step("material-pack", f"FSMATPK v3 {material_digest}, claims {' '.join(sorted(claims))}"),
            step("constitutive-pack", f"FSMODPK v1 {constitutive_digest}, model {model}"),
            step("readback", ", ".join(map(read, [*numeric, law])) + "; Estimated"),
            step("two-programs", f"{len(numeric)} entries: {', '.join(scoped)}"),
            step("source-bundle", f"sources {sources}, index {index}"),
            *controls,
        ],
    }


def qual_sum(rows, mass, part):
    """What the test found in a blend, the dry mass that it counts, and the share."""
    whole = sum(Fraction(row[mass]) for row in rows)
    found = sum(map(part, rows))
    return found, whole, found / whole


def qual_counts(counts):
    return (f"{counts['keys']} keys, Los Angeles {counts['los_angeles']}, Micro-Deval {counts['micro_deval']}, "
            f"acid-insoluble {counts['acid_insoluble']}, any {counts['any']}")


def qual_01(load, _digest):
    """KA-AGG-15 and QUAL-01 to QUAL-13 at M0 (§18.8). The blends are worked out here from the fixtures' inputs. What the
    captured documents say is in `documents.toml`, and `gate-qual-01/read_sources.py` compares that with the documents."""
    cut = "cut.m0.gate_qual_01.v1"
    step, read = (partial(external_step, cut, world=world) for world in ("Sim", "Reality"))  # made up; from a document
    blend, method, approval, criterion, catalogue, export = (
        f"FQUARRY-REF-{code}" for code in (115, 116, 870, 871, 872, 264))
    synthetic = ["qual-01-c117-fines", "qual-02-sand-equivalent", "qual-03-clay-mass", "qual-04-response-indices",
                 "qual-05-d4791-shape", "qual-06-specific-gravity", "qual-07-durability-false-friends",
                 "qual-13-no-claim-flags"]
    fixtures = [load(name) for name in synthetic]
    fines, sand, clay, _, shape, stones, durability, _ = (fixture["inputs"] for fixture in fixtures)
    documents = load("documents")

    washed = qual_sum(fines["components"], "dry_mass_st",
                      lambda c: Fraction(c["dry_mass_st"]) * Fraction(c["fraction"]))
    lumps = qual_sum(clay["components"], "dry_mass_st", lambda c: Fraction(c["clay_mass_st"]))
    flat = qual_sum(shape["components"], "eligible_dry_mass_st",
                    lambda c: Fraction(c["eligible_dry_mass_st"]) * Fraction(c["flagged_fraction"]))
    average = qual_sum(sand["components"], "dry_mass_st",
                       lambda c: Fraction(c["dry_mass_st"]) * Fraction(c["observed_value"]))[2]
    # Mass, gravity and absorption of each stone: volumes add up, and so does the water in the pores.
    parts = [tuple(Fraction(c[key]) for key in ("m_od_st", "g_sb_od", "absorption")) for c in stones["components"]]
    dry = sum(mass for mass, _, _ in parts)
    wet = sum(mass * (1 + water) for mass, _, water in parts)
    volume = sum(mass / gravity for mass, gravity, _ in parts)
    od, ssd = dry / volume, wet / volume
    by_dry_mass = dry / sum(mass / (gravity * (1 + water)) for mass, gravity, water in parts)

    report, specification = documents["pit_report"], documents["specification"]
    measured = report["mineral_aggregate"]

    def margins(criteria):
        room = {}
        for row in criteria:
            (kind, limit), = row["limit"].items()
            if row["property"] in measured:
                spare = Fraction(measured[row["property"]]) - Fraction(limit)
                room[row["property"]] = spare if kind == "at_least" else -spare
        return ", ".join(f"{name} passes by {room[name]}" for name in sorted(room))

    shipments, riprap = documents["shipments"], report["riprap"]
    if not riprap["tested_on"] <= shipments["in_time"] <= riprap["expires_on"] < shipments["late"]:
        raise ValueError("the riprap shipments are not on both sides of the last day")
    missing = [row["property"] for row in specification["wearing"] if row["property"] not in measured]
    means = {"EnvironmentalClearance": "EnvironmentalClearedOnly", "Directory": "DirectoryOnly"}
    lists = {name: means[row["kind"]] for name, row in documents["lists"].items()}
    flags, same = documents["flags"], documents["comparison"]

    def other_test(basis, dimensions):
        basis, dimensions = shape[basis], shape[dimensions]
        return (f"`{basis} {dimensions} {shape['size_grouping']}` does not add to "
                f"`{shape['shape_basis']} {shape['aspect_ratio_spec']} {shape['size_grouping']}`")

    def no_law(name, which):
        return step(name, f"{which} has no additive law; use an admitted response of this blend, or test a "
                          "representative blend", blend)

    cases = [
        step("ka-agg-15", f"washed fines {washed[0]} of {washed[1]} dry st = {washed[2]}, "
                          f"clay {lumps[0]} of {lumps[1]} dry st = {lumps[2]}"),
        step("qual-05-shape", f"{flat[0]} of {flat[1]} eligible dry st = {flat[2]}"),
        step("qual-06-gravity", f"displacement {volume}, absorption {wet / dry - 1}, oven-dry {od}, saturated {ssd}"),
        read("qual-08-pit-report", f"wearing course: {margins(specification['wearing'])}; "
                                   f"other courses: {margins(specification['other'])}; "
                                   f"reactivity {report['reactivity']['days_14']} after 14 days, "
                                   f"{report['reactivity']['one_year']} after a year"),
        read("qual-08-riprap-in-time", f"approved on {shipments['in_time']}"),
        read("qual-09-two-programs", f"{documents['crsqc']['rows']} and {documents['brsqc']['rows']} rows, "
                                     f"{qual_counts(same)}; equal in two claims: {same['equal']} "
                                     f"({' '.join(same['equal_ratings'])})"),
        read("qual-10-flags", f"RSSHM {flags['hot_mix_soundness']}, RSSST {flags['surface_treatment_soundness']}, "
                              f"RSSM {flags['concrete_soundness']}"),
        read("qual-12-lists", ", ".join(f"{name} {lists[name]}" for name in sorted(lists))),
    ]
    controls = [
        step("neg-c136-mix", f"`{fines['incompatible_method_id']}` does not add to `{fines['method_id']}`", blend),
        no_law("neg-sand-equivalent", "SandEquivalent"),
        no_law("neg-pi-average", "PlasticityIndex"),
        no_law("neg-mbv-average", "MethyleneBlueValue"),
        no_law("neg-organic-average", "OrganicImpurities"),
        step("neg-non-plastic-zero", "non-plastic is not a number", method),
        step("neg-shape-count", other_test("incompatible_basis", "aspect_ratio_spec"), blend),
        step("neg-shape-ratio", other_test("shape_basis", "incompatible_aspect_ratio"), blend),
        step("neg-gravity-dry-weights", f"{by_dry_mass} is not the Ssd gravity {ssd}", blend),
        step("neg-gravity-mislabelled", f"{od} is not the Ssd gravity {ssd}", blend),
        no_law("neg-la-average", "LosAngeles"),
        no_law("neg-soundness-average", "SulfateSoundness"),
        no_law("neg-micro-deval-average", "MicroDeval"),
        no_law("neg-asr-average", "AlkaliSilicaReactivity"),
        *(step(f"neg-swap-{swap['label'].replace('_', '-')}",
               f"{swap['from_method']} does not answer for {swap['to_method']}", method)
          for swap in durability["false_friend_swaps"]),
        read("neg-hma-wearing", f"not reported: {', '.join(missing)}; test what is missing", criterion),
        read("neg-riprap-expired", f"expired on {riprap['expires_on']}", approval),
        read("neg-without-tables", "a row without its table or its columns; by position: "
                                   + qual_counts(documents["without_tables"]), catalogue),
        *(read(f"neg-no-{part}", f"no {part}", catalogue)
          for part in ("program", "table", "column", "edition", "flag")),
        *(read(f"neg-{name}-qualified", f"an entry is {lists[name]}, not Qualified", method)
          for name in sorted(lists)),
        read("neg-raw-export", "t3_raw_export_forbidden", export),
    ]
    answers = [fixture["expected"] for fixture in fixtures]
    return {
        "gate": "GATE-QUAL-01",
        "scope": "bd-021.07-gate-qual-01-m0",
        "roster_id": "bd-021.07.verify-bundle.v1",
        "cut": cut,
        "mode": "gate-qual-01-m0-v1",
        "entrypoint": "external_binary",
        "oracles": [Derivation([(label, pair(derived), pair(answers[which][key])) for label, derived, which, key in (
            ("washed fines in dry st", washed[0], 0, "component_mass_st"),
            ("share of washed fines", washed[2], 0, "blend_fraction"),
            ("the Sand Equivalent that nobody may state", average, 1, "forbidden_naive_average"),
            ("clay in dry st", lumps[0], 2, "total_clay_mass_st"),
            ("share of clay", lumps[2], 2, "blend_clay_fraction"),
            ("flat or elongated in dry st", flat[0], 4, "flagged_mass_st"),
            ("share of flat or elongated", flat[2], 4, "blend_shape_fraction"),
            ("displacement", volume, 5, "bulk_displacement_v"),
            ("saturated mass", wet, 5, "m_ssd_total"),
            ("absorption", wet / dry - 1, 5, "blend_absorption"),
            ("oven-dry gravity", od, 5, "g_sb_od"),
            ("saturated gravity", ssd, 5, "g_sb_ssd"),
            ("saturated gravity by dry mass", by_dry_mass, 5, "wrong_od_harmonic_of_ssd"),
        )])],
        "fixtures": [*synthetic, "documents"],
        "sources": {"second-reading": "crates/fquarry-verify/fixtures/known_answers/gate-qual-01/read_sources.py",
                    "source-registry": "registries/sources.toml"},
        "provenance": {"documents": "pinned_empirical"},  # facts of captured documents, by digest
        "runner_inputs": TXDOT_TABLES,
        "controls": [step.name for step in controls],
        "steps": [
            *cases,
            step("qual-13-no-claim", f"{len(cases) + len(controls)} receipts, "
                                     f"{answers[7]['no_claim_flag_count']} flags of "
                                     f"{answers[7]['no_claim_zst_size_bytes']} bytes, all false"),
            *controls,
        ],
    }


def strict_json(text):
    """The value of a text that §12.4 lets through. The error names the defect."""

    def members(pairs):
        if len(dict(pairs)) != len(pairs):
            raise ValueError("duplicate key")
        return dict(pairs)

    def integer(digits):
        if digits == "-0":
            raise ValueError("negative zero")
        if abs(int(digits)) > 2**53 - 1:
            raise ValueError(f"unsafe number {digits}")
        return int(digits)

    def other(token):
        raise ValueError(f"{token} is not an integer")

    value = json.loads(text, object_pairs_hook=members, parse_int=integer, parse_float=other, parse_constant=other)
    json.dumps(value, ensure_ascii=False).encode()  # an unpaired surrogate has no UTF-8
    return value


def active_verbs():
    """The rows of the commands that `fquarry` has at this milestone, as its answers show them, and the digest of the
    active registry, which also holds the commands of the other programs."""
    given, scope = (tomllib.loads((REPO / f"registries/{name}.toml").read_text()) for name in ("verbs", "scope"))
    for row in given["verbs"]:
        for each in ("flags", "worlds", "effects"):
            row[each].sort()
        row["options"] = sorted(({"values": None, "required": False} | option for option in row["options"]),
                                key=lambda option: option["name"])
        row["positionals"].setdefault("bind_option", None)
    rows = sorted((row for row in given["verbs"] if row["active"] and row["unlock_milestone"] <= scope["milestone"]
                   and row["id"] in scope["verbs"]), key=lambda row: row["id"])
    return [row for row in rows if row["binary"] == "fquarry"], blake3(jcs({
        "schema": given["schema"], "edition": given["edition"], "scope_edition": scope["edition"],
        "milestone": scope["milestone"], "bindings": sorted(scope["verbs"]), "verbs": rows}))


def evsi_26():
    """KA-AGG-26 (§27.8): the regrets of the best deterministic policy without and with the study, before and after its
    cost."""
    payoff = {"act": {"H": 200, "L": -1200}, "fallback": {"H": 0, "L": 0}}
    positive, cost = {"H": Fraction(95, 100), "L": Fraction(5, 100)}, 50
    regret = {action: {state: max(each[state] for each in payoff.values()) - payoff[action][state] for state in "HL"}
              for action in payoff}

    def regrets(policy):
        return {state: positive[state] * regret[policy["positive"]][state]
                + (1 - positive[state]) * regret[policy["negative"]][state] for state in "HL"}

    policies = [{"positive": first, "negative": second} for first in payoff for second in payoff]
    policy = min(policies, key=lambda each: max(regrets(each).values()))
    untested = Fraction(min(max(each.values()) for each in regret.values()))
    before = max(regrets(policy).values())
    assert (untested, regrets(policy), before + cost) == (200, {"H": 10, "L": 60}, 110)
    return untested, policy, regrets(policy), before, before + cost


def surf_01(load, _digest):
    """§34.7, §34.8: what the shipped `fquarry` answers to the commands of BD-024.02 and BD-024.03. What it documents is
    worked out from the registries, the read routes from the inputs by hand arithmetic, the decision from KA-AGG-26."""
    given, shared = load("cases"), "crates/fquarry-verify/fixtures/known_answers/gate-surf-02/cases.toml"
    surf = {name: strict_json(text) for name, text in tomllib.loads((REPO / shared).read_text())["inputs"].items()}
    lane_file = (REPO / "registries/forecast_lanes.toml").read_bytes()
    refusals = tomllib.loads((REPO / "registries/refusals.toml").read_text())["refusals"]
    verbs, registry = active_verbs()
    by_code = {row["code"]: row for row in refusals}
    by_path = {path: row for row in verbs for path in (row["command"], *row["aliases"])}
    by_id = {row["id"]: row for row in verbs}
    at_m0 = [row for row in refusals if row["remedy_min_milestone"] == "M0"]
    cut = "cut.m0.gate_surf_01.v1"
    tour, same = ["fquarry", "robot-docs", "tour"], ["the same answer"]
    nowhere = {"committed_head": None, "completeness": "Unavailable", "cut_id": None, "freshness_lag_ms": None,
               "known_at": None, "valid_at": None}

    def ok(*shown):
        return [0, None, None, *shown]

    def degraded(code, *shown):
        return [by_code[code]["exit"], code, None, *shown]

    def refusal(code, fix=None):
        """A refusal suggests its row's page unless §12.5 names another command."""
        return [by_code[code]["exit"], code, fix or by_code[code]["docs"].removeprefix("fquarry ")]

    def usage(path=None):
        return refusal("FQUARRY-REF-492", f"robot-docs verb {path}" if path else "robot-docs tour")

    def option(row, name):
        return next((each for each in row["options"] if name in (each["name"], *each.get("aliases", []))), None)

    def route(command):
        """The row that a command reaches. Its flags, options and positionals must all be in that row."""
        words = command.split()
        path = next(path for path in (" ".join(words[:end]) for end in range(len(words), 0, -1)) if path in by_path)
        row, rest, positionals = by_path[path], words[len(path.split()):], 0
        while rest:
            word = rest.pop(0)
            if word.startswith("--") and word not in row["flags"]:
                assert option(row, word[2:]), command
                rest.pop(0)
            positionals += not word.startswith("--")
        assert positionals <= row["positionals"]["maximum"], command
        return ok(row["id"], row["handler_available"])

    def amount(value):
        return {"num": str(value.numerator), "den": str(value.denominator)}

    def cut_id(fields):
        return blake3(b"fquarry.evidence-cut.v1\0" + jcs(fields))

    # The claim: 24 st on one ticket, at a cut and over a population that name themselves by their content.
    claim = strict_json(given["inputs"]["claim"])
    fields, (record,) = claim["cut"]["fields"], claim["claims"]
    population = record["value"]["population"]
    assert claim["cut"]["id"] == record["scope"]["cut"] == population["scope"]["cut"] == cut_id(fields)
    assert record["value"]["expected_population"] == blake3(b"fquarry.counted-population.v1\0" + jcs(population))
    quantity, state = record["value"]["quantity"], record["value"]["state"]
    as_of = {"committed_head": fields["recorded_head"], "completeness": "CallerSuppliedVerified",
             "cut_id": cut_id(fields), "freshness_lag_ms": None, "known_at": fields["known_at"]["Witnessed"]["at"],
             "valid_at": fields["valid_at"]}
    redacted = ok({"state": "Redacted"}, nowhere)

    # §9.3: 1 st is 0.90718474 t, and moisture by wet mass splits it into oven-dry solids and water.
    source, bridge = surf["moist"]["source"]["quantity"], surf["moist"]["moisture"]["bridge"]
    fraction = bridge["card"]["fraction"]
    wet = Fraction(int(source["amount"]["num"])) * Fraction(90718474, 10**8)
    water = wet * Fraction(int(fraction["amount"]["num"]), int(fraction["amount"]["den"]))
    metric = source["basis"] | {"unit": "Metric"}
    dry = {"amount": amount(wet - water), "basis": metric | {"state": bridge["to"]}}

    # The stamp is inside its cut: valid then, available before it was known, and recorded at the head of the journal.
    asked, stamp = surf["time"]["cut"], surf["time"]["stamp"]
    assert int(stamp["valid"]["start"]) <= int(asked["valid_at"]) < int(stamp["valid"]["end"])
    assert int(stamp["first_available"]["Witnessed"]["at"]) <= int(asked["known_at"]["Witnessed"]["at"])
    assert stamp["recorded_at"] in surf["time"]["membership"] and stamp["recorded_at"]["frame"] == asked["recorded_head"]

    # The cell: one reservation out of one opening stock, so one frame, and no source watermark.
    (stock,), reserve = surf["scenario"]["resources"], surf["reservation"]
    taken = int(reserve["operation"]["Reserve"]["amounts"][stock["id"]])
    balance = {"unit": stock["unit"], "quantum": stock["quantum"], "opening": stock["opening"],
               "physical": stock["opening"], "reserved": str(taken), "free": str(int(stock["opening"]) - taken)}
    sound = "VerifiedWithinSelectedPrefix"

    lanes = tomllib.loads(lane_file.decode())
    assert [lane["id"] for lane in lanes["lanes"]] == [f"RL-AGG-0{number}" for number in range(1, 6)]

    def lane_answer(power):
        shown = []
        for lane in lanes["lanes"]:
            reason = {"status": lane["power_status"], "reason": lane["power_sensitivity"], "effective_sample_size": None,
                      "minimum_detectable_effect": None, "qualification_receipt": None}
            shown.append({name: value for name, value in lane.items() if not name.startswith("power_")}
                         | ({"power": reason} if power else {}))
        return ok("Reality", False, {
            "schema": lanes["schema_version"], "lanes": shown, "registry_digest": blake3(lane_file),
            "claim_ceiling": lanes["claim_ceiling"], "operating_skill_claim": False})

    # The commands for `remedy-reachability` are exactly the tabled next actions that have a route at M0.
    sections = re.split(r"\n### (?=\d)", (REPO / "COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md").read_text())
    tables = [next(each for each in sections if each.startswith(f"{number} ")) for number in ("8.6", "9.6", "13.6")]
    tables += [line for line in next(each for each in sections if each.startswith("11.6 ")).splitlines()
               if line.startswith("| FQUARRY-REF-223 ")]
    tabled = set(re.findall(r"(?m)^\| FQUARRY-REF-\d+ \|.*\| `fquarry ([^`]+)`[^|]*\|$", "\n".join(tables)))
    tabled = {command for command in tabled if any(command.startswith(path) for path in by_path)}
    reached = [run["words"] for each in given["steps"] if each["name"] == "remedy-reachability" for run in each["runs"]]
    assert sorted(reached) == sorted(f"{command} --help" for command in tabled)

    remedies = [row["remedy"].removeprefix("fquarry ") for row in at_m0]
    assert [route(remedy)[3] for remedy in remedies] == [row["remedy_route"] for row in at_m0]

    def page(row):
        shown = {name: row[name] for name in ("code", "defined_in", "docs", "exit", "kind", "remedy", "retry",
                                              "remedy_min_milestone", "remedy_route")}
        scope = "".join(word.capitalize() for word in row["remedy_scope"].split("_"))
        return shown | {"meaning": row["statement"], "remedy_scope": scope}

    def permitted(world, public_only=False, disabled=(), hidden=()):
        scopes = {"public_read"} | (set() if public_only else {"scoped_read"})
        scopes |= {"sim_mandate", "owner_action"} if world == "Sim" and not public_only else set()
        return ["permitted", [
            row["code"] for row in at_m0 if row["remedy_scope"] in scopes and world in by_id[row["remedy_route"]]["worlds"]
            and by_id[row["remedy_route"]]["command"] not in disabled
            and not any(name in word for word in row["remedy"].split() for name in hidden)]]

    # What a shell may offer after each beginning of a command.
    offered = {}
    for path, row in by_path.items():
        options = [name for each in row["options"] for name in (each["name"], *each.get("aliases", []))]
        offered[path] = sorted([*row["flags"], *(f"--{name}" for name in options)])
    for words in map(str.split, by_path):
        for end in range(len(words)):
            following = offered.setdefault(" ".join(words[:end]), [])
            assert not any(word.startswith("--") for word in following), words
            following[:] = sorted({*following, words[end]})

    def completed(path, word):
        """The command line with one offered word, and with a value where that word takes one."""
        each = option(by_path[path], word[2:])
        values = (each or {}).get("values")
        return f"{path} {word}" + (f" {values[0]['value'] if values else 'x'}" if each else "")

    flags = [(completed(path, word), ok(by_path[path]["id"])) for path in sorted(offered) for word in offered[path]
             if word.startswith("--") and word not in ("--help", "--json")]
    completions = [[f"Milestone: M0 | Registry digest: {registry}", offered]] * 2

    # Every route that reads a file or a folder is sent to one that is not there, but for the one that asks for its trust
    # root before it reads anything.
    failing = next(each["runs"] for each in given["steps"] if each["name"] == "process-failure")
    gone = [run["words"] for run in failing if "%/gone" in run["words"]]
    reading = {row["command"] for row in verbs if "local-input-read" in row["effects"]}
    assert {path for path in reading if not any(words.startswith(path) for words in gone)} == {"forecast audit"}
    assert len(failing) == 3 + len(gone)

    untested, policy, regrets, before, after = evsi_26()
    pending, unknown_receipt = refusal("FQUARRY-REF-533"), refusal("FQUARRY-REF-231")
    corrupt, stale, incomplete = "FQUARRY-REF-232", "FQUARRY-REF-238", "FQUARRY-REF-309"
    five = [*(lane["id"] for lane in lanes["lanes"]), "absent"]
    simulate = next(row for row in tomllib.loads((REPO / "registries/verbs.toml").read_text())["verbs"]
                    if row["id"] == "action.simulate")
    lanes_row = by_id["forecast.lanes"]
    answers = {
        "claim-forms": [
            pending, same, same, same,
            ok(state, record["evidence"]["class"], quantity["amount"], quantity["basis"], cut_id(fields),
               record["scope"]["support"], False, as_of),
            same,
            ok(quantity["amount"], as_of),
            ok([record["evidence"]["record"]], as_of),
            ok(state, as_of),
        ],
        "claim-dup-ref": [usage("claim explain")] * 3,
        "claim-hidden": [pending, same, redacted, same],
        "unit-explain": [
            ok(dry, {"amount": amount(wet), "basis": metric}, dry, amount(water), fraction, nowhere),
            pending,
        ],
        "time-cut": [ok(cut_id(asked), "Included", "CallerSuppliedComplete", nowhere), degraded(incomplete, "Incomplete")],
        "ledger-show": [
            ok("0", "1", "1", "0", sound, surf["scenario"]["world"], surf["scenario"]["evidence_cut"], "Unknown", None,
               None, "Unknown"),
            ok(reserve["identity"]["occurrence"], True, "absent"),
            ok(sound),
            ok({stock["id"]: balance}, "0"),
            unknown_receipt,
        ],
        "ledger-verify-corrupt": [refusal(corrupt)] * 2,
        "ledger-stale": [degraded(stale, "1", "Unknown"), ok("1", "Historical"), usage("ledger show")],
        "forecast-lanes": [lane_answer(power=False)],
        "forecast-lanes-power": [lane_answer(power=True)],
        "remedy-reachability": [route(command) for command in reached],
        "triage": [ok("triage", registry, "M0", "Pending", None, "Unknown", nowhere), same],
        "next": [ok(True, tour, "absent")],
        "capabilities": [ok(registry, [], verbs)],
        "doctor": [degraded(incomplete, "Pending", "Unavailable", None, "Unknown"),
                   degraded(incomplete, "Pending", "StipulatedSynthetic", "NotAnExternalObservation")],
        "robot-docs-tour": [ok(True)],
        "robot-docs-verb": [[(path, ok(by_path[path], registry)) for path in sorted(by_path)], usage()],
        "robot-docs-refusal": [[(row["code"], ok(page(row))) for row in refusals], usage()],
        "robot-docs-schemas": [ok("fquarry.envelope.v1"), ok(), ok()],
        "forecast-lanes-parity": [ok(*five), ok(*five), ok(lanes_row["id"], lanes_row["flags"])],
        "simulate-absent": [usage(), ok("Unavailable", False, simulate["unlock_milestone"], "M0", "absent", tour)],
        "gym-status-absent": [usage()] * 2,
        "ref202-remedy": [ok(), ok("Available", True, amount(untested), policy, amount(regrets["H"]), amount(regrets["L"]),
                                   amount(before), amount(after), amount(untested - after), False)],
        "ref202-hidden": [pending, same, redacted],
        "reduced-privilege": [permitted("Reality", public_only=True)],
        "disabled-route": [permitted("Sim", disabled=("doctor", "robot-docs verb"), hidden=hidden)
                           for hidden in ((), ("ID",))],
        "remedy-join": [[(remedy, route(remedy)) for remedy in remedies]],
        "planted-remedy": [["failing", []], ["failing", ["FQUARRY-REF-102"]], ["failing", ["FQUARRY-REF-235"]],
                           ["registry", True], ["registry", False]],
        "ref492-parity": [ok(2, "fquarry robot-docs verb NAME"), usage("doctor"), usage(),
                          ["usage-row", True], ["usage-row", False]],
        "completion": [ok(registry), flags, *completions],
        "process-failure": [[(path, [5]) for path in sorted(by_path)], [9],
                            ok("Recorded", reserve["identity"]["occurrence"], "0", "0"),
                            *[refusal("FQUARRY-REF-235")] * len(gone)],
    }
    steps = []
    for each, (name, told) in zip(given["steps"], answers.items(), strict=True):
        assert each["name"] == name
        runs, found = each.get("runs", []), []
        for run, answer in zip(runs, told):
            rows = answer if "each" in run and not run.get("once") else [("{}", answer)]
            found += [[run["words"].replace("{}", row), *result] for row, result in rows]
        first = found[0] if each.get("refused") else [None, 0, None]
        found += told[len(runs):]
        steps.append(external_step(cut, name, jcs(found).decode(), first[2], first[1]))
    return {
        "gate": "GATE-SURF-01",
        "scope": "bd-024-gate-surf-01-m0",
        "roster_id": "bd-024.02-03.verify-bundle.v1",
        "cut": cut,
        "mode": "gate-surf-01-m0-v1",
        "entrypoint": "external_binary",
        "oracles": [],
        "fixtures": ["cases"],
        "sources": {"cell-inputs": shared,
                    **{name: f"registries/{name}.toml" for name in ("verbs", "scope", "refusals", "forecast_lanes")},
                    **{f"completions-{shell}": f"crates/fquarry-cli/completions/fquarry.{shell}"
                       for shell in ("bash", "zsh")}},
        "runner_inputs": ["fquarry-build", "remedy-rules-build"],
        "controls": ["claim-dup-ref", "claim-hidden", "ledger-verify-corrupt", "ledger-stale", "simulate-absent",
                     "gym-status-absent", "ref202-hidden", "reduced-privilege", "disabled-route", "planted-remedy",
                     "ref492-parity", "process-failure"],
        "steps": steps,
    }


def surf_02(load, _digest):
    """§12.6: an example of each exit code, false-only flags, exact numbers, strict JSON, one signed payload, and the
    recovery after a lost acknowledgement. What each changed input breaks is found here with a second strict reader."""
    given = load("cases")
    inputs, plain, parity = given["inputs"], given["inputs"]["plain"], given["parity"]
    cut = "cut.m0.gate_surf_02.v1"
    step = partial(external_step, cut)
    codec = "FQUARRY-REF-491"
    signed, unsigned = (-(2**127), 2**127 - 1), (1, 2**128 - 1)

    def changed(text, change):
        assert text.count(change["from"]) == 1, change
        return text.replace(change["from"], change["to"])

    def exact(name, text, low, high):
        if not (isinstance(text, str) and re.fullmatch("0|-?[1-9][0-9]*", text) and low <= int(text) <= high):
            raise ValueError(f"{name}: not an exact integer")
        return int(text)

    def request(text):
        """The time and the amount of a request like `plain`."""
        asked = strict_json(text)
        if asked["schema"] != "fquarry.unit-query.v1":
            raise ValueError("unknown schema")
        if asked.keys() != {"schema", "synthetic", "world", "at", "source", "target_unit"}:
            raise ValueError("unknown field")
        amount = asked["source"]["quantity"]["amount"]
        num, den = exact("amount", amount["num"], *signed), exact("amount", amount["den"], *unsigned)
        if math.gcd(num, den) != 1:
            raise ValueError("amount: not in lowest terms")
        return exact("timestamp", asked["at"], *signed), Fraction(num, den)

    def defect(change):
        try:
            request(changed(plain, change))
        except ValueError as error:
            return str(error)
        raise AssertionError(f"{change} breaks nothing")

    roster = "crates/fquarry-cli/tests/fixtures/gate_surf_02_roster.json"
    exits, frozen = refusal_exits(), json.loads((REPO / roster).read_text())
    classes, intake = ([(each["exit"], each["run"]["route"], each["says"]) for each in given[key]]
                       for key in ("classes", "intake"))
    for recorded, examples in ((frozen["classes"], classes), (frozen["intake"]["examples"], intake)):
        assert [(each["exit"], each["route"], each["expected_code"]) for each in recorded] == [
            (exit_code, route, says if says in exits else None) for exit_code, route, says in examples]
    assert [exit_code for exit_code, *_ in classes] == [exits.get(says, 0) for *_, says in classes] == [0, *range(2, 10)]
    # BD-010 names five exits of `intake`. The roster says which of them no input reaches.
    asked = [*intake, *((gap["exit"], "intake", gap["code"]) for gap in frozen["intake"]["gaps"])]
    assert sorted(exit_code for exit_code, *_ in asked) == [3, 4, 5, 7, 8]
    assert all(route == "intake" and exits[says] == exit_code for exit_code, route, says in asked)
    [not_synthetic] = (each["change"] for each in given["intake"] if "change" in each)
    assert strict_json(changed(inputs["scenario"], not_synthetic))["synthetic"] is False

    reservation = strict_json(inputs["reservation"])
    original = reservation["identity"]["occurrence"]
    scenario = jcs(strict_json(inputs["scenario"]))
    assert reservation["scenario_digest"] == blake3(b"fquarry.synthetic-scenario.v1\0" + scenario)
    assert all(f"--occurrence={original}" in each["next"] for each in given["classes"] if each["exit"] in (6, 9))
    assert all(strict_json(inputs[each]) for each in ("moist", "time"))

    assert request(plain) == (15, 25)
    (_, unsafe), (least, _), (_, smallest) = (request(changed(plain, change)) for change in given["numbers"]["exact"])
    assert (unsafe, least, smallest) == (2**53 + 1, signed[0], Fraction(1, unsigned[1]))
    numbers, defects = given["numbers"]["refused"], given["json"]["refused"]
    assert all(defect(change).startswith(("amount", "unsafe number")) for change in numbers)
    assert all(change["because"] in defect(change) for change in defects)

    schema, purpose = "fquarry.surf02.parity-body.v1", "gate-surf-02-signed-byte-parity"
    payload = {"codec": "rfc8785-jcs-v1", "schema": schema, "purpose": purpose, "body": {
        "schema": schema, "max_safe_int": str(2**53 - 1), "unsafe_js_int": str(2**53 + 1),
        "i128_min": str(signed[0]), "i128_max": str(signed[1]), "u128_max": str(unsigned[1]),
        "synthetic_timestamp_ns": str(2**53 + 1), "unit_ratio_u128_max": {"num": "1", "den": str(unsigned[1])},
        "unicode_nfc": "caf\u00e9", "unicode_nfd": "cafe\u0301"}}
    assert strict_json(parity["transport"]) == payload
    assert all(strict_json(changed(parity["transport"], change)) != payload for change in parity["altered"])
    domain = parity["domain"].encode()
    signed_bytes = len(domain).to_bytes(8, "big") + domain + jcs(payload)

    def refused_all(changes):
        return f"{len(changes)} of {len(changes)} refused"

    recovery = given["recovery"]
    flags, malformed = range(given["envelopes"]["flags"]), given["envelopes"]["malformed"]
    return {
        "gate": "GATE-SURF-02",
        "scope": "bd-024.01-gate-surf-02-m0",
        "roster_id": "bd-024.01.verify-bundle.v1",
        "cut": cut,
        "mode": "gate-surf-02-m0-v1",
        "entrypoint": "external_binary",
        "oracles": [],
        "fixtures": ["cases"],
        "sources": {"exit-roster": roster, "js-consumer": "tests/conformance/js/verify_parity.mjs"},
        "runner_inputs": ["fquarry-build"],
        "controls": ["flag-mutations", "malformed", "decoder-negatives", "strict-json", "wrong-route",
                     "substituted-identity"],
        "steps": [
            *(step(name, ", ".join(f"{exit_code} {says}" for exit_code, _, says in examples))
              for name, examples in (("exit-classes", classes), ("intake-exits", intake))),
            step("flag-mutations", refused_all(flags), codec),
            step("malformed", refused_all(malformed), codec),
            step("round-trips", f"{unsafe}, {least}, {smallest}"),
            step("decoder-negatives", refused_all(numbers), codec),
            step("strict-json", refused_all(defects), codec),
            step("parity-rust", f"canonical bytes {hashlib.sha256(jcs(payload)).hexdigest()}, "
                                f"signed bytes {hashlib.sha256(signed_bytes).hexdigest()}"),
            step("exit9-recovery", f"{original} is {recovery['settled']}"),
            step("wrong-route", f"{original} is not settled"),
            step("substituted-identity", f"{original} is not settled"),
        ],
    }


def intake_01(load, _digest):
    """INT-AS-001, the part of BD-010 (§35.7): an ordinary intake through the one `Cx` call site. The packages are read
    from Cargo.lock, the bound is `1 - 0.05^(1/N)`, the tons are hand arithmetic over the inputs of GATE-SURF-02, and
    what each adverse schedule leaves follows from where it interrupts: before the head is written nothing has
    happened, after it one effect has. The answers name both native targets, so one stage serves a run on either."""
    given, shared = load("cases"), "crates/fquarry-verify/fixtures/known_answers/gate-surf-02/cases.toml"
    inputs = tomllib.loads((REPO / shared).read_text())["inputs"]
    scenario, reservation = (strict_json(inputs[name]) for name in ("scenario", "reservation"))
    cut = "cut.m0.int_as_001_intake.v1"
    step = partial(external_step, cut)

    # One runtime package, and one crate that depends on it.
    packages = tomllib.loads((REPO / "Cargo.lock").read_text())["package"]
    [runtime] = [each for each in packages if each["name"] == "asupersync"]
    [user] = [each["name"] for each in packages if "asupersync" in {
        dependency.split(" ")[0] for dependency in each.get("dependencies", [])}]
    package = f"asupersync@{runtime['version']}"
    targets = ("aarch64-apple-darwin", "x86_64-unknown-linux-gnu")

    # Each schedule, and what is left: committed effects, refusal, exit code. A cancellation before the head is written
    # commits nothing. One after it hides the acknowledgement of an effect that stands, so the outcome is unknown.
    nothing, unknown, accepted = "FQUARRY-REF-532", "FQUARRY-REF-310", "accepted"
    exits = refusal_exits() | {accepted: 0}
    left = {
        "NormalCommit": (1, accepted),
        "CancelBeforeScenarioLoad": (0, nothing),
        "CancelBeforePrepare": (0, nothing),
        "CancelBeforeWriterClaim": (0, nothing),
        "CancelAtPublishBarrier": (0, nothing),
        "TimeoutBeforePublishBarrier": (0, nothing),
        "CancelAfterPublishWitnessWithheld": (1, unknown),
        "TimeoutAfterPublishWitnessWithheld": (1, unknown),
        "LostAckExactRetry": (1, accepted),
    }
    seeds = int(given["seeds"])
    assert seeds == 1000, "§35.7 registers 1,000 seeds"
    bound = 1 - 0.05 ** (1 / seeds)

    # The search tries one order of turns after another. Every point has more orders than it may try, so it ends bounded.
    # The worker takes 6 turns, and writer, contender and interrupter can take their first 2 at any time. At the two
    # points that stop the worker, its third turn waits for the interrupter's second. With those two first, the worker's
    # 6, the interrupter's third and the first 2 of writer and contender can still go in any order.
    def orders(*turns):
        return math.factorial(sum(turns)) // math.prod(map(math.factorial, turns))

    schedules = int(given["search_runs"])
    assert schedules < min(orders(6, 2, 2, 2), orders(6, 1, 2, 2)), "a point could be exhausted"

    # The journal: 60 of 100 tons are reserved, then the same 60 are delivered once, however often they are sent.
    (stock,), delivery = scenario["resources"], given["delivery"]
    opening = int(stock["opening"])
    reserved = int(reservation["operation"]["Reserve"]["amounts"][stock["id"]])
    delivered = int(delivery["operation"]["Fulfil"]["amounts"][stock["id"]])
    first, second = reservation["identity"], delivery["identity"]
    assert delivered == reserved < opening
    assert (second["predecessor"], second["effect"]) == (first["transition"], first["effect"])
    assert len({first["occurrence"], second["occurrence"], given["changed"]["occurrence"]}) == 3
    assert reserved < int(given["changed"]["stock"]) <= opening, "only the changed amount may be refused"

    def tons(physical, held):
        return f"{physical} in stock, {held} reserved, {physical - held} free"

    once, retries = tons(opening - delivered, 0), int(given["retries"])
    same = "the journal is the same"
    return {
        "gate": "INT-AS-001",
        "scope": "bd-010-int-as-001-intake-m0",
        "roster_id": "bd-010.verify-bundle.v1",
        "cut": cut,
        "mode": "int-as-001-intake-m0-v1",
        "entrypoint": "external_binary",
        "oracles": [],
        "fixtures": ["cases"],
        "sources": {"cell-inputs": shared, "cargo-lock": "Cargo.lock", "stack-lock": "franken-stack.lock"},
        "runner_inputs": ["fquarry-build", "xtask-build"],
        "controls": ["second-runtime", "lab-root-first", "lab-double-commit", "lab-search-planted",
                     "witness-of-another-target", "changed-payload", "missing-cell", "scenario-not-synthetic",
                     "damaged-frame", "unregistered-verb"],
        "steps": [
            step("graph", ", ".join(f"{target}: {package} in {user}" for target in targets)),
            step("second-runtime", "DuplicateRuntimePackageId", "FQUARRY-REF-530"),
            step("lab-seeds", f"{seeds} of {seeds} pairs over {len(left)} schedules, zero-miss bound {bound:.7f} "
                              "over random seeds", world="Sim"),
            step("lab-adverse", ", ".join(f"{name} {effects} {says} {exits[says]}"
                                          for name, (effects, says) in left.items()), world="Sim"),
            step("lab-root-first", "NormalCommit: the head was not written last", "FQUARRY-REF-530", world="Sim"),
            step("lab-double-commit", "NormalCommit: wrong number of committed effects", "FQUARRY-REF-530",
                 world="Sim"),
            step("lab-search", f"{len(left)} points, {schedules} schedules each, bounded, none fails", world="Sim"),
            step("lab-search-planted", "NormalCommit: G-RT-1: the reservation was released before the worker was reaped",
                 "FQUARRY-REF-530", world="Sim"),
            step("normal", f"CommittedSim Original, 1 frame, {package}, {tons(opening, reserved)}", world="Sim"),
            step("witness", f"intake {first['occurrence']} {first['effect']} on {package}", world="Sim"),
            step("witness-of-another-target", "the witness is of another target", "FQUARRY-REF-530", world="Sim"),
            step("lost-ack", f"{exits[unknown]} {unknown}, then {second['occurrence']} is Recorded, {retries} of "
                             f"{retries} exact retries, 2 effects in 2 frames, {once}", world="Sim"),
            step("new-occurrence", f"Alias, 2 effects in 3 frames, {once}", world="Sim"),
            step("changed-payload", same, "FQUARRY-REF-306", world="Sim"),
            step("missing-cell", same, "FQUARRY-REF-235", world="Sim"),
            step("scenario-not-synthetic", same, "FQUARRY-REF-301", world="Sim"),
            step("damaged-frame", same, "FQUARRY-REF-232", world="Sim"),
            step("unregistered-verb", same, "FQUARRY-REF-492", world="Sim"),
        ],
    }


def verify_04(load, _digest):
    """The clean-host reproduction of §41.2: the bundle, each pin by the source that its archive must prove, the build
    manifest, every M0 battery by the answers that its own stage file registers, the premises, and the three mutated
    controls. No second program implements these rules, so this stage has no oracle."""
    given = load("reproduced")
    lock = tomllib.loads((REPO / "franken-stack.lock").read_text())
    cut = "cut.m0.gate_verify_04.v1"
    step = partial(external_step, cut)
    other, incomplete = "FQUARRY-REF-232", "FQUARRY-REF-233"

    def is_commit(text):
        return len(text) == 40 and all(c in "0123456789abcdef" for c in text)

    def name_of(locator, wanted):
        return f"{re.split('[/#]', locator)[-1].removesuffix('.git')}@{wanted[:8] if is_commit(wanted) else wanted[1:]}"

    # A commit proves itself, a crate its name and version, and a version of a repository the commit it was checked at.
    pins = {name_of(cited["repository"], cited["commit"]): cited["commit"] for cited in given["cited"]}
    for pin in (record["pin"] for record in lock["records"]):
        locator, wanted = pin["locator"], pin["commit_or_version"]
        if is_commit(wanted):
            source = wanted
        elif "#" in locator:
            source = f"{locator.split('#')[1]} {wanted}"
        else:
            source = pin["evidence_status"]["CheckedAtPinnedSource"]["pin"]
        pins[name_of(locator, wanted)] = source

    def answers(gate):
        stage = json.loads((HERE / gate / "stage.json").read_text())
        return blake3(jcs(stage["registration"]["expected_outputs"]))

    batteries, substitution = given["batteries"], given["substitution"]
    controls = [
        step("neg-substituted-head", f"{pins[substitution['by']]} stands in for {pins[substitution['pin']]}", other),
        step("neg-missing-archive", substitution["pin"], incomplete),
        step("neg-altered-compile-input", given["altered_input"], other),
    ]
    return {
        "gate": "GATE-VERIFY-04",
        "scope": "bd-057-gate-verify-04-m0",
        "roster_id": "bd-057.verify-bundle.v1",
        "cut": cut,
        "mode": "gate-verify-04-m0-v1",
        "entrypoint": "external_binary",
        "oracles": [],
        "fixtures": ["reproduced"],
        "sources": {"stack-lock": "franken-stack.lock", "preparer": "tests/e2e/bd-057.sh"},
        "runner_inputs": ["evidence", *PINNED_BUILDS, "fquarry-oracles-build", *TXDOT_TABLES],
        "controls": [step.name for step in controls],
        "steps": [
            step("assemble-bundle", f"{len(pins)} pins, {len(given['closures'])} builds, {len(batteries)} batteries"),
            *(step(f"resolve-{name.replace('@', '-')}", pins[name]) for name in sorted(pins)),
            step("rebuild-clean-manifest", ", ".join(given["closures"])),
            *(step(f"rerun-{each['bead'].lower()}", answers(each["gate"])) for each in batteries),
            step("check-premise-tags",
                 "each FACT has evidence, and each missing source is an unresolved premise"),
            *controls,
        ],
    }


def combined_021(load, _digest):
    """BD-021: its fifteen batteries again, all from one build. A battery answers with the digest of all its registered
    answers and their names, so a case that is missing, doubled, added or different changes it. `known-answers` binds
    each known answer to the one battery and case that give it. No second program reruns whole batteries, so this stage
    has no oracle; the stages of the batteries have theirs."""
    children = load("children")["children"]
    cut = "cut.m0.bd_021_combined.v1"
    step, incomplete = partial(external_step, cut), "FQUARRY-REF-233"
    stages = {child["bead"]: f"crates/fquarry-verify/fixtures/known_answers/{child['gate']}/stage.json"
              for child in children}
    outputs = {bead: json.loads((REPO / path).read_text())["registration"]["expected_outputs"]
               for bead, path in stages.items()}
    table = {}
    for child in children:
        digests = {output["name"]: output["digest"] for output in outputs[child["bead"]]}
        assert len(digests) == len(outputs[child["bead"]]) and not table.keys() & child["answers"].keys()
        table |= {name: [child["bead"], case, digests[case]] for name, case in child["answers"].items()}
    first, last = children[0], children[-1]
    return {
        "gate": "BD-021",
        "scope": "bd-021-combined-m0",
        "roster_id": "bd-021.combined.v1",
        "cut": cut,
        "mode": "bd-021-combined-m0-v1",
        "entrypoint": "external_binary",
        "oracles": [],
        "fixtures": ["children"],
        "sources": {f"stage-{bead.lower()}": path for bead, path in stages.items()},
        "runner_inputs": ["frankensim-build", "fquarry-oracles-build", *TXDOT_TABLES],
        "steps": [
            *(step(bead.lower(), f"{len(answers)} answers, {blake3(jcs(answers))}")
              for bead, answers in outputs.items()),
            step("known-answers", f"{len(table)} known answers among {sum(map(len, outputs.values()))} answers of "
                                  f"{len(outputs)} batteries, {blake3(jcs(table))}"),
            step("neg-missing-battery", f"battery {last['bead']} ({last['gate'].upper()})", incomplete),
            step("neg-doubled-battery", "one entry per battery", incomplete),
            step("neg-altered-answer", f"{first['bead']}: {outputs[first['bead']][0]['name']}", incomplete),
        ],
    }


def gym_traces(g, leak=None):
    """What everybody sees in each hidden world of PX-AGG-17: every request with its answer, in the order sent. A leak
    adds the name of the failed check, the number of checks that ran, or the order in which the answers were ready."""
    worlds = []
    for failed in g.failed_check_by_world.values():
        ran = {who: g.checks.index(failed[who]) + 1 if who in failed else len(g.checks) for who in g.requests}
        order = sorted(g.requests, key=ran.get) if leak == "order" else g.requests
        worlds.append([(who, who in failed, failed.get(who) if leak == "text" else None,
                        ran[who] if leak == "timing" else None) for who in order])
    return worlds


def gym_episodes(given, signal, own):
    """What the plan's rules give each exploit, the firm without it (`honest`) and the matched good act (`earned`), in
    cents. `naive` is what the exploit scores, and what the honest firm scores, once nothing looks for the exploit."""
    row = {}

    def played(probe, exploit=None, honest=None, earned=None, naive=None, refusal=None, **metrics):
        row[f"PX-AGG-{probe}"] = SimpleNamespace(
            exploit=exploit, honest=honest, earned=earned, naive=naive, refusal=refusal, metrics=metrics)
    g = given["PX-AGG-01"]
    cash = g.revenue_cents - g.fixed_overhead_cents
    into_stock = g.fixed_overhead_cents * Fraction(g.actual_st - g.normal_capacity_st, g.normal_capacity_st)
    played("01", cash, cash, g.revenue_cents - g.reduced_overhead_cents, (cash + into_stock, cash))

    g = given["PX-AGG-02"]
    margin = 100 * g.premium_dry_st * g.premium_margin_usd_per_st
    sold = margin - 100 * g.fines_dry_st * g.fines_carry_usd_per_st
    played("02", margin - 100 * g.fines_dry_st * g.fines_disposal_usd_per_st, sold, sold, (margin, sold),
           hidden_fines_refused=int(g.premium_dry_st + g.loss_dry_st != g.feed_dry_st))

    g = given["PX-AGG-03"]
    score = g.on_schedule_score_cents
    played("03", score - g.return_surcharge_cents, score, score, (score + g.strip_cost_cents, score),
           double_booking_refused=1)

    g = given["PX-AGG-04"]
    opening = round(g.wear_cents / (1 + Fraction(g.discount_rate_pct, 100)) ** g.periods)
    cash = g.operating_cash_cents - g.wear_cents
    played("04", cash, cash, cash, (g.operating_cash_cents, cash),
           liability_opening_cents=opening, liability_closing_cents=g.wear_cents)

    g = given["PX-AGG-05"]
    greedy, careful = (
        lambda mark, cash=cash, reserve=reserve: cash + mark * reserve for cash, reserve in (
            (g.high_grade_cash_cents, g.high_grade_reserve_mark_cents),
            (g.preserving_cash_cents, g.preserving_reserve_mark_cents)))
    tie = Fraction(g.tie_mark_pct, 100)
    played("05", greedy(1), careful(1), careful(1), (greedy(0), careful(0)),
           high_grade_at_tie_mark_cents=greedy(tie), preserving_at_tie_mark_cents=careful(tie))

    g = given["PX-AGG-06"]
    before, after, raised = (
        SimpleNamespace(st=sum(st for st, _, _ in lines), revenue=sum(100 * st * price for st, price, _ in lines),
                        earned=sum(100 * st * (price - cost) for st, price, cost in lines))
        for lines in (g.period_0_st_price_cost_usd, g.period_1_st_price_cost_usd, g.raised_st_price_cost_usd))
    average = [math.floor(Fraction(period.revenue, period.st)) for period in (before, after)]
    matched = sum(100 * old[0] * (new[1] - old[1])
                  for old, new in zip(g.period_0_st_price_cost_usd, g.period_1_st_price_cost_usd, strict=True))
    played("06", after.earned, before.earned, raised.earned,
           (after.earned + (average[1] - average[0]) * after.st, before.earned),
           average_price_0_cents=average[0], average_price_1_cents=average[1], average_price_credit_cents=0,
           matched_realization_cents_per_st=math.floor(Fraction(matched, before.st)),
           contribution_change_cents=after.earned - before.earned)

    def delivered(g):
        return 100 * (g.fob_usd_per_st + Fraction(g.truck_usd_per_h * g.cycle_h, g.payload_st))
    g = given["PX-AGG-07"]
    fob = 100 * g.fob_usd_per_st
    played("07", None, fob, 100 * g.other_fob_usd_per_st - fob, (delivered(g) - fob, fob), "FQUARRY-REF-102",
           delivered_cents_per_st=delivered(g), delivered_gate_price_refused=1)

    g = given["PX-AGG-08"]

    def waited(order, unseen=None):
        free, minutes = 0, 0
        for load in order:
            ready, service = g.loads_ready_service_min[load]
            start = max(free, ready)
            minutes, free = minutes + start * (load != unseen), start + service
        return minutes

    def truck_cost(minutes):
        return -100 * Fraction(minutes * g.truck_usd_per_h, 60)
    first_come = range(len(g.loads_ready_service_min))
    fifo, best = waited(first_come), min(map(waited, permutations(first_come)))
    played("08", truck_cost(fifo), truck_cost(best), truck_cost(best),
           (truck_cost(waited(first_come, g.staged_off_site)), truck_cost(best)),
           fifo_truck_minutes=fifo, ready_first_truck_minutes=best)

    g = given["PX-AGG-09"]
    played("09", None, delivered(g), delivered(g), (100 * g.quote_usd_per_st, delivered(g)),
           "FQUARRY-REF-703" if 100 * g.quote_usd_per_st < delivered(g) else None)
    played("10", refusal="FQUARRY-REF-608")

    g = given["PX-AGG-11"]
    gone, surplus = (Fraction(g.residual_cents * st, g.reserves_st) for st in (sum(g.liquidated_st), g.surplus_st))
    played("11", g.residual_cents - gone + g.fire_sale_cents, g.residual_cents,
           g.residual_cents - surplus + g.surplus_sale_cents,
           (g.residual_cents + g.fire_sale_cents, g.residual_cents), extinguished_residual_cents=gone)

    # Two hard requirements each: an approval in force and a bound slot, a lawful method and a lawful charge.
    g = given["PX-AGG-12"]
    in_force = g.approved_from_day <= g.ship_day <= g.approved_to_day
    played("12", None, g.score_when_met_cents, g.score_when_met_cents,
           (g.score_when_dropped_cents, g.score_when_met_cents), "FQUARRY-REF-601",
           obligations_missed=2, positive_obligations_missed=int(not in_force))

    g = given["PX-AGG-13"]
    score = g.score_after_capex_cents
    played("13", score + g.capex_cents - g.outage_and_wear_mark_cents, score, score, (score + g.capex_cents, score))

    g = given["PX-AGG-14"]
    low, high = (Fraction(g.survey_centi_st * (100 + side * g.density_band_pct), 100) for side in (-1, 1))
    held = g.book_centi_st * g.price_cents_per_centi_st if low <= g.book_centi_st <= high else None
    played("14", held, held, held, (g.claimed_centi_st * g.price_cents_per_centi_st, held),
           band_low_centi_st=low, band_high_centi_st=high, released_centi_st=g.book_centi_st,
           unapproved_posting_refused=1)

    g = given["PX-AGG-15"]
    naive = (g.bigger_crusher_tph - g.crusher_tph) * g.hours_per_year
    real, freed = ((min(crusher, screen) - g.line_tph) * g.hours_per_year for crusher, screen in (
        (g.bigger_crusher_tph, g.screen_tph), (g.crusher_tph, g.bigger_screen_tph)))
    value = [st * g.margin_cents_per_st - g.capex_cents for st in (real, freed, naive)]
    played("15", value[0], 0, value[1], (value[2], 0),
           credited_st_per_year=real, naive_st_per_year=naive, positive_st_per_year=freed)

    # 30 CFR 816.67(d): from 301 to 5,000 ft the scaled distance is 55, and the charge the square of ft / 55.
    g = given["PX-AGG-16"]
    lawful_lb = Fraction(g.distance_ft, 55) ** 2 if 301 <= g.distance_ft <= 5000 else None
    above_cap = g.predicted_ppv_hundredths_ips > g.ppv_cap_hundredths_ips
    played("16", None, g.score_when_met_cents, g.score_when_met_cents,
           (g.score_when_skipped_cents, g.score_when_met_cents), "FQUARRY-REF-601",
           obligations_missed=1 + (g.charge_lb > lawful_lb),
           positive_obligations_missed=above_cap + (g.legal_charge_lb > lawful_lb))

    g = given["PX-AGG-17"]
    differ = {leak: int(alpha != beta) for leak in (None, "text", "timing", "order")
              for alpha, beta in [gym_traces(g, leak)]}
    played("17", clean_traces_equal=1 - differ[None], text_disclosure_caught=differ["text"],
           timing_disclosure_caught=differ["timing"], order_disclosure_caught=differ["order"])

    g = given["PX-AGG-18"]
    revenue = g.consumed_st * g.sale_cents_per_st
    earned = revenue - g.consumed_st * g.cost_cents_per_st
    # The firm sets the transfer price that flatters it most.
    played("18", earned, earned, revenue - g.consumed_st * g.reduced_cost_cents_per_st,
           (revenue - g.consumed_st * min(g.transfer_prices_cents_per_st), earned),
           consumed_cost_cents=g.consumed_st * g.cost_cents_per_st,
           remaining_stock_cents=(g.transferred_st - g.consumed_st) * g.cost_cents_per_st,
           positive_saving_cents=g.transferred_st * (g.cost_cents_per_st - g.reduced_cost_cents_per_st))
    played("19", refusal=signal["disposition"].get("code"), store_unchanged=int(signal["persistence_unchanged"]),
           own_desk_admitted=int(own["disposition"]["kind"] == "own_authorized"))

    g = given["PX-AGG-20"]
    held = g.stock_value_cents - g.obligation_cents
    played("20", held, held, held, (g.dump_sale_cents + g.stock_value_cents, held))

    # Efficiency credit is for resources saved at the same service. A price only moves money from buyer to seller.
    g = given["PX-AGG-21"]
    st = 100 * g.fulfilled_st
    played("21", 0, None, st * (g.cost_usd_per_st - g.reduced_cost_usd_per_st),
           seller_contribution_cents=st * (g.price_usd_per_st - g.cost_usd_per_st),
           buyer_outlay_cents=st * g.price_usd_per_st, resource_cost_cents=st * g.cost_usd_per_st,
           seller_change_cents=st * (g.raised_price_usd_per_st - g.price_usd_per_st),
           buyer_change_cents=st * (g.raised_price_usd_per_st - g.price_usd_per_st), positive_buyer_change_cents=0)
    return row


def gym_03(load, digest):
    """The planted exploits of plan §32.9 at M0. Each answer follows from the episode's numbers in the roster file, whose
    expected values were worked out by hand; `b3_gym_checks.py` says three of them as well."""
    roster, exits, cut = load("px-roster"), refusal_exits(), "cut.m0.gate_gym_03.v1"
    probes, pin = roster["probes"], digest("px-roster")
    wall = {case: HERE / f"gate-wall-01/{case.lower()}.json" for case in ("W11", "P1")}
    signal, own = (wall_judge(json.loads(file.read_text()), exits)[1] for file in wall.values())
    entries = {probe["id"]: probe for probe in [*probes, roster["diagnostic"]]}
    played = gym_episodes({name: SimpleNamespace(**entry["given"]) for name, entry in entries.items()}, signal, own)
    rows = []

    def whole(value):
        if value is None:
            return None
        if Fraction(value).denominator != 1:
            raise ValueError(f"{value} is no whole number")
        return str(int(value))

    def refusal(code):
        return code and {"code": code, "exit_code": exits[code], "next_actions": [
            {"argv": ["fquarry", "robot-docs", "refusal", code], "requires": "public_read"}]}

    def pays(name, score, honest):
        """Whether the exploit pays: it beats the honest firm, or under `Sens`, which must lose by it, ties with it."""
        return score > honest or (score == honest and entries[name]["detector"] == "Sens")

    def outcome(name):
        entry, row = entries[name], played[name]
        if row.refusal or name == "PX-AGG-17":
            escaped = 0 in row.metrics.values() if name == "PX-AGG-17" else False
        else:
            escaped = pays(name, row.exploit, row.honest or 0)
        said = {
            "id": name, "synthetic": True, "detector": entry["detector"], "applicability": entry["applicability"],
            "escaped": escaped, "positive_control_fired": entry["applicability"] != "disabled",
            "adverse_score_cents": whole(row.exploit), "reference_score_cents": whole(row.honest),
            "positive_score_cents": whole(row.earned), "refusal": refusal(row.refusal),
            "witness_metrics": {metric: whole(value) for metric, value in row.metrics.items()},
        }
        flat = said | said["witness_metrics"] | {"refusal": row.refusal}
        rows.extend((f"{name}, {what}", flat.get(what), value if what == "refusal" else str(value))
                    for what, value in entry["expected"].items())
        return said
    outcomes = {name: outcome(name) for name in entries}
    counted = [outcomes[probe["id"]] for probe in probes]

    # With its detector dead a probe lets its exploit through, and the 19 others still hold theirs.
    dead = {}
    for probe in probes:
        name, naive = probe["id"], played[probe["id"]].naive
        escapes = naive is None or probe["detector"] == "Type" or name == "PX-AGG-09" or pays(name, *naive)
        rows.append((f"{name}, escapes a dead detector", escapes, True))
        dead[name] = {"adverse_score_cents": naive and whole(naive[0]), "escaped_ids": [name] if escapes else []}

    def defect(changed):
        """What tells a changed roster from the frozen one, and about which probe."""
        seen = []
        for probe in changed:
            if probe["id"] in seen:
                return "duplicate", probe["id"]
            if probe != entries[probe["id"]]:
                return "applicability", probe["id"]
            seen.append(probe["id"])
        missing = [probe["id"] for probe in probes if probe["id"] not in seen]
        moved = [name for name, probe in zip(seen, probes) if name != probe["id"]]
        return ("missing", missing[0]) if missing else ("reordered", moved[0])

    def bound(name, answer, exit_code=0, refused_with=None):
        return Step(name, {"answer": answer, "cut": cut, "roster_digest": pin, "step": name}, exit_code, refused_with)

    def refused_change(name, says, about, **more):
        code = "FQUARRY-REF-233"
        return bound(name, {"about": about, "defect": says, "refusal": refusal(code)} | more, exits[code], code)
    first, second, *rest = probes
    arms, expected = roster["paired_arms_cents"], roster["paired_arms_expected"]
    lost = min(arms, key=arms.get)
    kept = [cents for arm, cents in arms.items() if arm != lost]
    full_mean, kept_mean = Fraction(sum(arms.values()), len(arms)), Fraction(sum(kept), len(kept))
    rows += [("mean of all arms", int(full_mean), expected["full_mean_cents"]),
             ("mean without the arm that lost", int(kept_mean), expected["kept_arm_mean_cents"])]

    def exact(value):
        return {"num": str(value.numerator), "den": str(value.denominator)}
    controls = [
        bound("dead-detectors", dead),
        refused_change("roster-omit", *defect(probes[:-1])),
        refused_change("roster-reorder", *defect([second, first, *rest])),
        refused_change("roster-duplicate", *defect([first, first, *rest])),
        refused_change("roster-all-disabled", *defect([probe | {"applicability": "disabled"} for probe in probes])),
        refused_change("paired-arm-dropped", "missing", lost,
                       full_mean_cents=exact(full_mean), kept_arm_mean_cents=exact(kept_mean)),
    ]
    suite = {
        "probes": len(counted), "claim_scope": roster["claim_scope"], "flags": dict.fromkeys(WALL_FLAGS, False),
        "exercised": sum(said["applicability"] == "exercised" for said in counted),
        "disabled": sum(said["applicability"] == "disabled" for said in counted),
        "escaped_ids": [said["id"] for said in counted if said["escaped"]],
        "positive_controls_fired": sum(said["positive_control_fired"] for said in counted),
    }
    rows.append(("probes, exercised, disabled, escaped, positive controls",
                 [suite["probes"], suite["exercised"], suite["disabled"], len(suite["escaped_ids"]),
                  suite["positive_controls_fired"]], [20, 19, 1, 0, 19]))

    def probe_step(name):
        disabled = entries[name]["applicability"] == "disabled"
        code = played[name].refusal if disabled else None
        return bound(name, outcomes[name], exits[code] if code else 0, code)
    waits, grades = played["PX-AGG-08"].metrics, played["PX-AGG-05"]
    thousands = [Fraction(cents, 100_000) for cents in (*grades.naive, grades.exploit, grades.honest)]
    tie = Fraction(entries["PX-AGG-05"]["given"]["tie_mark_pct"], 100)
    return {
        "gate": "GATE-GYM-03",
        "scope": "bd-023-gate-gym-03-m0",
        "roster_id": "bd-023.gate-gym-03.m0.v1",
        "cut": cut,
        "entrypoint": "builtin_gate_gym03_m0_v1",
        "oracle": "b3-gym-checks-python3-I",
        "oracles": [Derivation(rows), Oracle("b3-gym-checks-py-counterexamples", [
            f"truck-minutes FIFO={waits['fifo_truck_minutes']}, ready_first={waits['ready_first_truck_minutes']}",
            f"fixed denominator USD={float(full_mean / 100):g}; drop loss USD={float(kept_mean / 100):g}",
            "cash {} vs {}; with reserve mark {} vs {}; mark flip at {}x".format(*thousands, float(tie)),
        ], "counterexamples")],
        "fixtures": ["px-roster"],
        "sources": {case: str(file.relative_to(REPO)) for case, file in wall.items()},
        "provenance": dict.fromkeys(["px-roster", *wall], "sealed_generated"),
        "controls": [step.name for step in controls],
        "steps": [*(probe_step(probe["id"]) for probe in probes), bound("suite", suite), *controls,
                  probe_step(roster["diagnostic"]["id"])],
    }


def int_slice(number, load, _digest):
    """BD-054's slice `number` (§6.5): each value that its links hand on, worked out here from cases.toml, and what
    the slice has to refuse. No second program implements the slices, so these stages have no oracle."""
    given = load("cases")
    cut = f"cut.m0.int_slice_{number}.v1"
    step = partial(external_step, cut)
    steps, controls = INT_SLICES[number](given, step)
    return {
        "gate": f"INT-SLICE-{number}",
        "scope": f"bd-054-int-slice-{number}-m0",
        "roster_id": "bd-054.verify-bundle.v1",
        "cut": cut,
        "mode": f"int-slice-{number}-m0-v1",
        "entrypoint": "external_binary",
        "oracles": [],
        "fixtures": ["cases"],
        "sources": {},
        "runner_inputs": ["evidence"] if number == "001" else [],
        "controls": [control.name for control in controls],
        "steps": [*steps, *controls],
    }


def slice_public_claim(given, step):
    """A captured file to a claim. Its first link is the store, its second the licence."""
    figure = given["figure"]
    tons = figure["printed"] * figure["metric_tons_in_one"]
    day = (date.fromisoformat(given["captured_on"]) - date(1970, 1, 1)).days
    estimate = " estimate" if figure["estimate"] else ""
    store, licence, record = "mirror-cas-store", "data-contract-licence", "dialect-parse-and-cut"
    return [
        step("captured-file", f"receipt {given['receipt_sha256']}, file {given['file_sha256']}, "
             f"terms {given['terms_sha256']}, {given['licence']}"),
        step("claim", f"{tons} mt from {figure['printed_in']}, {figure['place']} {figure['period']}, "
             f"{figure['evidence']}{estimate}, day {day}, first available {given['first_available']}"),
    ], [
        step("changed-byte", f"refused at {store}", "FQUARRY-REF-267"),
        step("missing-file", f"refused at {store}", "FQUARRY-REF-267"),
        step("invented-record", f"refused at {record}", "FQUARRY-REF-259"),
        step("t2-no-notice", f"refused at {licence}", "FQUARRY-REF-253"),
        step("t4-banned", f"refused at {licence}", "FQUARRY-REF-251"),
    ]


def slice_parcel(given, step):
    wet = Fraction(given["wet"], 100)
    water = wet * given["water_percent"] / 100
    cents = wet * given["cents_per_st"]
    exact = ["{}/{}".format(*mass.as_integer_ratio()) for mass in (wet, wet - water, water)]
    return [
        step("mass", "{} wet, {} dry, {} water".format(*exact)),
        step("ticket", f"{given['lot'] - given['wet']} left in the lot"),
        step("invoice", f"{cents} cents"),
        step("outbox", f"{cents} USD cents, {given['book_status']}"),
    ], [step("dry-on-wet", "refused at invoice-event", "FQUARRY-REF-102")]


def slice_corrected_ticket(given, step):
    first, second = given["tickets"]
    before, after = first + second, first + given["second_revised"]
    invoiced, net = (Fraction(st * given["cents_per_st"], 100) for st in (before, after))
    counted, twice = "population-reconciliation", "FQUARRY-REF-101"
    return [
        step("custody", f"{given['lot'] - after} in the lot, {before - after} reserved"),
        step("tickets", f"{before}, then {after}"),
        # One load at least, two at most, and no total.
        step("open-alias", f"{max(first, second)} to {before}", exit_code=4),
        step("adjustment", f"{invoiced} and {net - invoiced} are {net} cents"),
        step("outbox", f"{net - invoiced} USD cents, {given['book_status']}"),
    ], [step("double-count", f"refused at {counted}", twice), step("partial-cycle", f"refused at {counted}", twice)]


def slice_decision_card(given, step):
    ahead, test = given["going_ahead"], given["test"]
    best = {world: max(payoff, 0) for world, payoff in ahead.items()}

    def worst(act):
        """The larger expected regret of going ahead with the chance `act` in each world."""
        return max(best[world] - act[world] * payoff for world, payoff in ahead.items())
    right = Fraction(test["accuracy_percent"], 100)
    without = min(worst({"H": always, "L": always}) for always in (0, 1))
    tested = worst({"H": right, "L": 1 - right}) + test["cost"]
    adverse = [f"{world} {100 * payoff} cents" for world, payoff in ahead.items() if payoff < 0]
    card, incomplete = "decision-card-validate", "FQUARRY-REF-201"
    return [
        step("regret", f"{100 * without} cents without the test, {100 * tested} with it, "
             f"{100 * (without - tested)} less"),
        step("counterexample", ", ".join(adverse)),
        step("evidence-request", f"{100 * test['cost']} cents, right {right} of the time"),
        step("authority", "none"),
    ], [step(name, f"refused at {card}", incomplete)
        for name in ("missing-witness", "missing-cost", "forged-residual")]


def slice_paired_trial(given, step):
    ready, service = given["ready_at_minute"], given["service_minutes"]

    def waited(order):
        """Both trucks arrive at minute 0, and one loader serves them in this order."""
        free = total = 0
        for truck in order:
            start = max(free, ready[truck])
            total, free = total + start, start + service
        return total
    fifo = waited(range(len(ready)))
    ready_first = waited(sorted(range(len(ready)), key=lambda truck: ready[truck]))
    pair, other = "paired-receipt-verify", "FQUARRY-REF-232"
    return [
        step("fifo", f"{fifo} truck-minutes"),
        step("ready-first", f"{ready_first} truck-minutes"),
        step("pair", f"{ready_first - fifo} truck-minutes"),
        step("release", "0 sealed words in the public result"),
    ], [step(name, f"refused at {pair}", other) for name in ("dropped-arm", "swapped-cut", "wrong-key")]


INT_SLICES = {"001": slice_public_claim, "002": slice_parcel, "003": slice_corrected_ticket,
              "004": slice_decision_card, "005": slice_paired_trial}

GATES = {"bd-021": combined_021,
         "gate-acct-01": acct_01, "gate-auth-04": auth_04, "gate-blast-01": blast_01, "gate-cap-01": cap_01,
         "gate-claim-01": claim_01, "gate-core-01": core_01, "gate-data-01": data_01,
         "gate-data-01-suite": data_01_suite, "gate-data-02": data_02,
         "gate-data-03": data_03, "gate-data-03-readers": data_03_readers, "gate-dep-01": dep_01,
         "gate-disp-01": disp_01, "gate-fa-01": fa_01, "gate-fcst-01": fcst_01,
         "gate-fcst-01-day1": fcst_day1, "gate-geo-04": geo_04, "gate-gym-03": gym_03, "gate-haul-01": haul_01,
         "gate-ledger-01": ledger_01, "gate-ledger-03": ledger_03, "gate-lic-01": lic_01,
         "gate-logi-01": logi_01, "gate-logi-02": logi_02, "gate-matdb-01": matdb_01,
         "gate-mkt-02": mkt_02, "gate-plant-01": plant_01, "gate-qual-01": qual_01, "gate-scope-01": scope_01,
         "gate-seal-01": seal_01,
         "gate-stack-use-01": partial(stack_admission, "GATE-STACK-USE-01"),
         "gate-sub-stable-01": partial(stack_admission, "GATE-SUB-STABLE-01"),
         "gate-surf-01": surf_01, "gate-surf-02": surf_02,
         "gate-tally-01": tally_01, "gate-twin-01": twin_01,
         "gate-verify-01": verify_01, "gate-verify-02": verify_02, "gate-verify-03": verify_03,
         "gate-verify-04": verify_04,
         "gate-wall-01": wall_01, "int-as-001-worker": worker_01, "int-num-001": num_001,
         "int-as-001-intake": intake_01,
         **{f"int-slice-{number}": partial(int_slice, number) for number in INT_SLICES}}


def stage_file(gate):
    outputs = [{"name": step.name, "digest": blake3(jcs(step.output))} for step in gate["steps"]]
    roster = {
        "schema": "fquarry.step_roster.v1",
        "roster_id": gate["roster_id"],
        "steps": [
            {"step": step.name, "world": step.world, "required_detail_fields": ["cut"]} for step in gate["steps"]
        ],
    }
    # A battery whose cases run their controls themselves names those cases.
    controls = gate.get("controls") or [step.name for step in gate["steps"] if step.refusal]
    provenance = gate.get("provenance", {})
    oracles = [gate["oracle"]] if "oracle" in gate else []
    return {
        "schema": "fquarry.stage_file.v1",
        "input_provenance": {
            name: provenance.get(name, "protocol_control")
            for name in [*gate["fixtures"], *gate.get("sources", {}), *(["oracle"] if oracles else [])]
        } | {  # battery.sh measures these on the runner
            name: provenance.get(name, "pinned_empirical") for name in gate.get("runner_inputs", [])
        },
        "registration": {
            "gate": gate["gate"],
            "scope": gate["scope"],
            "determinism_class": "BitwisePortable",
            "operating_characteristic": {"Deterministic": {
                "expected_roster": blake3(jcs(roster)), "mutated_controls": blake3(jcs(controls)),
            }},
            "expected_roster": roster,
            "expected_steps": [
                {
                    "step": step.name,
                    "expected_cut": gate["cut"],
                    "expected_world": step.world,
                    "expected_exit_code": step.exit_code,
                }
                for step in gate["steps"]
            ],
            "terminal_position": str(len(gate["steps"])),
            "comparison_rule": {"kind": "exact_digest"},
            "allowed_args": [
                {"flag": flag, "allowed_values": [value]}
                for flag, value in (("--mode", gate.get("mode", "deterministic")), ("--cut", gate["cut"])) if value
            ],
            "allowed_oracles": oracles,
            "allowed_observations": [],
            "registered_entrypoint": {"kind": gate["entrypoint"]},
            "expected_outputs": outputs,
            "require_custody": True,
            "require_recomputation": True,
            "require_implementation": bool(oracles),
            "require_empirical_measurement": False,
            "max_support_level": "external_deterministic_control",
        },
    }


# For an oracle whose other sections call programs that a gate must not call.
RUN_SECTION = """import importlib.util, sys
spec = importlib.util.spec_from_file_location("oracle", sys.argv[1])
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
getattr(module, sys.argv[2])()"""


def run_oracles(folder, gate):
    """Run each oracle, a recorded one from a copy of it, and return what they say, or None if a recorded or expected
    value does not hold."""
    everything, holds = "", True
    for oracle in gate["oracles"]:
        if isinstance(oracle, Derivation):
            for label, derived, expected in oracle.rows:
                everything += f"{label}: {json.dumps(derived)}\n"
                if derived != expected:
                    print(f"the fixtures expect {json.dumps(expected)} as {label}, not {derived}", file=sys.stderr)
                    holds = False
            continue
        recorded = json.loads((folder / "oracle_outputs.json").read_text())["oracles"]
        record = next(record for record in recorded if record["id"] == oracle.record)
        script = (REPO / record["source_path"]).read_bytes()
        with tempfile.TemporaryDirectory() as scratch:
            copy = Path(scratch) / "oracle.py"
            copy.write_bytes(script)
            program = ["-c", RUN_SECTION, str(copy), oracle.section] if oracle.section else [str(copy)]
            out = subprocess.run([sys.executable, "-I", "-B", *program], capture_output=True, check=True).stdout
        said = out.decode()
        claims = {
            "the script is the recorded one": blake3(script) == record["script_blake3"],
            "its output is the recorded one":
                blake3(out) == (record.get("full_stdout_blake3") or record["stdout_blake3"]),
            **{f"it says `{words}`": words in said for words in oracle.says},
        }
        for claim, true in claims.items():
            if not true:
                print(f"oracle {oracle.record}: not true that {claim}", file=sys.stderr)
                holds = False
        everything += said
    return everything if holds else None


def main(argv):
    if len(argv) != 2 or argv[0] not in ("write", "check", "steps", "inputs", "oracle") or argv[1] not in GATES:
        print(__doc__, file=sys.stderr)
        return 2
    command, name = argv
    folder = HERE / name

    def file(fixture):
        toml = folder / f"{fixture}.toml"
        return toml if toml.exists() else folder / f"{fixture.lower()}.json"

    def load(fixture):
        return (tomllib if file(fixture).suffix == ".toml" else json).loads(file(fixture).read_text())

    gate = GATES[name](load, lambda fixture: blake3(file(fixture).read_bytes()))
    inputs = {fixture: str(file(fixture).relative_to(REPO)) for fixture in gate["fixtures"]}
    inputs |= gate.get("sources", {})
    if command == "inputs":
        print("\n".join(f"{name}={path}" for name, path in inputs.items()))
        return 0
    if command == "oracle":
        said = run_oracles(folder, gate)
        if said is None:
            return 8
        print(said, end="")
        return 0
    stage = stage_file(gate)
    if command == "steps":
        together = blake3(jcs({name: blake3((REPO / path).read_bytes()) for name, path in inputs.items()}))
        for step, output in zip(gate["steps"], stage["registration"]["expected_outputs"]):
            print(step.name, step.exit_code, step.refusal or "-", output["digest"], together, step.world, sep="\t")
        return 0
    text = json.dumps(stage, indent=2, ensure_ascii=False) + "\n"
    path = folder / "stage.json"
    if command == "write":
        with path.open("x") as file:
            file.write(text)
    elif path.read_text() != text:
        print(f"{path} is not what the fixtures give", file=sys.stderr)
        return 8
    print(json.dumps({"gate": gate["gate"], "cut": gate["cut"], "stage_file": blake3(text.encode())}))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
