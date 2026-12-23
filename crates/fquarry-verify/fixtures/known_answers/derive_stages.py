#!/usr/bin/env python3
"""Derive the registered stage of a known-answer battery from its fixtures, without any product code.

A gate's `stage.json` is what the verifier registers before a run: the steps in order, their exits, and the digest of
each step's canonical output. Every value here comes from the fixture files, whose expected answers were derived by hand
or by a pinned oracle (see each gate's README), so a wrong product answer cannot register itself as the expected one.

    python3 -I derive_stages.py write gate-cap-01    create stage.json (it must not exist yet)
    python3 -I derive_stages.py check gate-cap-01    exit 8 unless stage.json is exactly what the fixtures give
    python3 -I derive_stages.py steps gate-cap-01    one line per step: name, exit, refusal or -, output digest, and the
                                                     digest of all input files together
    python3 -I derive_stages.py inputs gate-cap-01   each input file, as NAME=PATH
    python3 -I derive_stages.py oracle gate-cap-01   run the gate's oracles and print what they say; exit 8 unless each
                                                     says what the fixtures expect, and each recorded program is still
                                                     the recorded one with the recorded output
"""

import json
import subprocess
import sys
import tempfile
import tomllib
from fractions import Fraction
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[3]
sys.dont_write_bytecode = True
sys.path.append(str(REPO / "tests/e2e/lib"))
from b3sum import blake3_hex as blake3  # noqa: E402


def jcs(value) -> bytes:
    """RFC 8785 bytes. Every value here is a string, a bool, null or a small integer, and every key is ASCII."""
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode()


class Step:
    """A step with the output it must produce. A control also has a refusal code."""

    def __init__(self, name, output, exit_code=0, refusal=None):
        self.name, self.output, self.exit_code, self.refusal = name, output, exit_code, refusal


class Oracle:
    """What a recorded oracle must say for the fixtures to hold. `section` names the one function of it to run."""

    def __init__(self, record, says, section=None):
        self.record, self.says, self.section = record, says, section


class Derivation:
    """An oracle for a gate without a recorded one: rows of a label, the value worked out here from the fixtures' inputs
    in exact fractions, and the value that the fixtures expect."""

    def __init__(self, rows):
        self.rows = rows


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
        observed_npv_display_m=ranking["terminal_eaa_lead_pct_1dp"],
        observed_npv_exact_ratio=ranking["terminal_eaa_lead_exact_ratio"],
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


GATES = {"gate-acct-01": acct_01, "gate-cap-01": cap_01, "gate-logi-01": logi_01}


def stage_file(gate):
    outputs = [{"name": step.name, "digest": blake3(jcs(step.output))} for step in gate["steps"]]
    roster = {
        "schema": "fquarry.step_roster.v1",
        "roster_id": gate["roster_id"],
        "steps": [
            {"step": step.name, "world": "Replay", "required_detail_fields": ["cut"]} for step in gate["steps"]
        ],
    }
    controls = [step.name for step in gate["steps"] if step.refusal]
    provenance = gate.get("provenance", {})
    return {
        "schema": "fquarry.stage_file.v1",
        "input_provenance": {
            name: provenance.get(name, "protocol_control")
            for name in [*gate["fixtures"], *gate.get("sources", {}), "oracle"]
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
                    "expected_world": "Replay",
                    "expected_exit_code": step.exit_code,
                }
                for step in gate["steps"]
            ],
            "terminal_position": str(len(gate["steps"])),
            "comparison_rule": {"kind": "exact_digest"},
            "allowed_args": [
                {"flag": "--mode", "allowed_values": ["deterministic"]},
                {"flag": "--cut", "allowed_values": [gate["cut"]]},
            ],
            "allowed_oracles": [gate["oracle"]],
            "allowed_observations": [],
            "registered_entrypoint": {"kind": gate["entrypoint"]},
            "expected_outputs": outputs,
            "require_custody": True,
            "require_recomputation": True,
            "require_implementation": True,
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

    def raw(fixture):
        return (folder / f"{fixture}.toml").read_bytes()

    gate = GATES[name](lambda fixture: tomllib.loads(raw(fixture).decode()), lambda fixture: blake3(raw(fixture)))
    inputs = {fixture: str((folder / f"{fixture}.toml").relative_to(REPO)) for fixture in gate["fixtures"]}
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
            print(step.name, step.exit_code, step.refusal or "-", output["digest"], together, sep="\t")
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
