"""Independent B8 arithmetic and contradiction probes. Standard library only."""

from fractions import Fraction as F


def dollars(value):
    cents = round(value * 100)
    sign = "-" if cents < 0 else ""
    whole, remainder = divmod(abs(cents), 100)
    return f"{sign}{whole:,}.{remainder:02d}"


def allocated_cents(total, weights):
    shares = [total * 100 * F(weight, sum(weights)) for weight in weights]
    amounts = [int(share) for share in shares]
    order = sorted(range(len(shares)), key=lambda i: (amounts[i] - shares[i], i))
    for index in order[:total * 100 - sum(amounts)]:
        amounts[index] += 1
    assert sum(amounts) == total * 100
    return [F(amount, 100) for amount in amounts]


def run(case, values, equals):
    rendered = [dollars(value) for value in values]
    assert rendered == equals, (case, rendered, equals)
    print(case, " | ".join(rendered))


def present_value(cash, rate):
    return sum(F(amount) / (1 + rate) ** t for t, amount in enumerate(cash))


def main():
    # R4 §3.10 inputs, expressed in USD and declared short tons where needed.
    invoice_product, invoice_freight, carrier = 18_000, 7_500, 7_000
    gross = invoice_product + invoice_freight
    net = gross - carrier
    run("KAT-01", [gross, net, F(invoice_product, 1000),
                   gross * F("0.0825"), net * F("0.0725")],
        ["25,500.00", "18,500.00", "18.00", "2,103.75", "1,341.25"])
    assert gross - carrier == net
    assert round(F("20.625") * 100) == 2062  # TX example requires 2063 instead.
    print("TAX-ROUNDING: exact half-even 20.62 vs TX example 20.63 USD")

    product_tons = [40_000, 20_000, 25_000, 12_000]
    prices = [20, 21, 13, 9]
    weights = [tons * price for tons, price in zip(product_tons, prices, strict=True)]
    pool = 1_100_000
    byproduct_nrv = 12_000 * F("8.50")
    run("KAT-02 RSV", allocated_cents(pool, weights),
        ["532,365.40", "279,491.83", "216,273.44", "71,869.33"])
    physical = allocated_cents(pool, product_tons)
    run("KAT-02 PHYSICAL", physical + [physical[-1] - byproduct_nrv],
        ["453,608.25", "226,804.12", "283,505.16", "136,082.47", "34,082.47"])
    run("KAT-02 BYPRODUCT", allocated_cents(int(pool - byproduct_nrv), weights[:-1]),
        ["516,763.75", "271,300.97", "209,935.28"])

    absorption = 450_000 * F(60_000, 110_000)
    run("KAT-03", [absorption, 450_000 - absorption], ["245,454.55", "204,545.45"])
    survey = 35_400 * F("1.40")
    variance = survey - (52_000 + 40_000 - 38_500 - 3_000)
    assert variance == -940
    assert (survey * F(".97"), survey * F("1.03")) == (F("48073.2"), F("51046.8"))
    run("KAT-04", [variance * F("13.309")], ["-12,510.46"])
    run("KAT-05", [F(180_000, 100_000), F(2_400_000, 12_000_000)], ["1.80", "0.20"])

    h1 = F(60_000_000, 75_000_000) * 1_000_000
    h2 = (60_000_000 - h1) / 89_000_000 * 1_000_000
    run("KAT-06", [h1, h2, h1 + h2, F(".8") * 200_000],
        ["800,000.00", "665,168.54", "1,465,168.54", "160,000.00"])

    property_gross = 1_400_000 * 18 + 600_000 * (26 - 8) - 2_000_000
    cost_depletion = F(8_000_000, 100_000_000) * 2_000_000

    def depletion(rate, deductible_cost):
        pct = min(property_gross * rate, max(0, F(property_gross - deductible_cost, 2)))
        return max(pct, cost_depletion)

    run("KAT-07", [property_gross, cost_depletion, depletion(F(".05"), 27_500_000),
                   depletion(F(".14"), 27_500_000), depletion(F(".05"), 32_000_000),
                   depletion(F(".05"), 34_000_000)],
        ["34,000,000.00", "160,000.00", "1,700,000.00", "3,250,000.00", "1,000,000.00",
         "160,000.00"])
    run("KAT-07 CFR example", [420_000 * F(95_439, 301_000)], ["133,170.70"])

    aro = F(5_000_000) / F("1.06") ** 20
    revision = F(1_000_000) / F("1.07") ** 15
    run("KAT-08", [aro, aro * F(".06"), aro / 20, aro * F("1.06") ** 5,
                   revision, revision * F(".07"), aro * F("1.06") ** 20],
        ["1,559,023.63", "93,541.42", "77,951.18", "2,086,325.30",
         "362,446.02", "25,371.22", "5,000,000.00"])

    advance = 500_000 - 300_000 * F("1.20")
    royalty_expense = 550_000 * F("1.20")
    run("KAT-09", [advance, royalty_expense - advance, royalty_expense],
        ["140,000.00", "520,000.00", "660,000.00"])
    q1_gross = 30_000 * 16
    rebate = q1_gross * F(".03")
    run("KAT-10", [q1_gross - rebate, rebate], ["465,600.00", "14,400.00"])
    accrued_gross_q3 = 70_000 * 16
    old_liability_q3 = accrued_gross_q3 * F(".03")
    run("KAT-10 catch-up", [-old_liability_q3], ["-33,600.00"])

    def consolidate(transfer_price):
        revenue = 10_000 * transfer_price
        profit_in_bins = 1000 * (transfer_price - 13)
        standalone_cost = 10_000 * 13 + 9000 * transfer_price
        return standalone_cost - revenue + profit_in_bins, 1000 * transfer_price - profit_in_bins

    run("KAT-11", list(consolidate(20)), ["117,000.00", "13,000.00"])
    assert consolidate(20) == consolidate(30) == consolidate(10)
    print("TRANSFER-MUTATION: 10 / 20 / 30 USD/st give identical consolidated cost and lot value")
    run("KAT-12", [(180_000 - F(70_000 + 50_000, 2)) * 6], ["720,000.00"])
    book = (380, 90, 20, -15, 25)
    tax = (60, 40, 20, 0, 0)
    net_deferred = (sum(book) - sum(tax)) * F(".25")
    assert net_deferred == 95
    run("KAT-13 (USD M)", [F(395) / 4, F(15) / 4, net_deferred,
                           sum(book) - net_deferred, 500 - (sum(book) - net_deferred),
                           500 - sum(book)],
        ["98.75", "3.75", "95.00", "405.00", "95.00", "0.00"])

    bases = [F("4985.4"), F("1964.8"), F("2568.3")]
    reported = [F("21.98"), F("8.66"), F("11.33")]
    half_cent = F(".005")
    lower = max([F("226.75")] + [n / (p + half_cent) for n, p in zip(bases, reported)])
    upper = min([F("226.85")] + [n / (p - half_cent) for n, p in zip(bases, reported)])
    assert lower < F("226.77") < upper
    assert not lower < F("226.8") < upper
    print(f"KAT-14 fixed printed numerators: {float(lower):.6f} to {float(upper):.6f} million reported tons (ties depend on rounding policy)")
    assert [dollars(value / F("226.77")) for value in bases] == [dollars(x) for x in reported]
    run("KAT-15", [1_200_000 * F(".15"), 800_000 * F(".215"), 1_200_000 * F(".02")],
        ["180,000.00", "172,000.00", "24,000.00"])

    # Pinned FA source layout only: one-byte identifiers and no dimensions.
    header = len(b"fa:external-subledger-detail:v1") + 16 + 2 * (4 + 1) + 4 + 4
    min_row = 32 + 16 + 1 + 4 + 16 + 4
    assert header + min_row * 111 <= 8192 < header + min_row * 112
    print(f"KAT-16 source bound: {header} + 128 x {min_row} = {header + 128 * min_row} bytes, cap 8192")

    quarry_cash = [-10]
    for year in range(1, 11):
        margin = 2 * (22 * F("1.02") ** (year - 1) - 12 * F("1.025") ** (year - 1))
        quarry_cash.append(margin - 2 - (8 if year == 10 else 0))
    rate = F(".10")
    quarry_npv = present_value(quarry_cash, rate)
    run("DCF (USD M)", [quarry_npv, quarry_npv + F(15) / (1 + rate) ** 10, quarry_npv + 10],
        ["104.07", "109.85", "114.07"])
    run("EQUAL EBITDA (USD M)", [present_value([-10] + [5] * 5, rate),
                                present_value([-10] + [5] * 2, rate)], ["8.95", "-1.32"])

    gross_rock = 100 * F("2.55")
    deductions = [F(".08"), F(".05"), F(".04"), F(".03"), F(".10")]
    additive = gross_rock * (1 - sum(deductions))
    sequential = gross_rock
    for deduction in deductions:
        sequential *= (1 - deduction)
    run("RESERVES (Mst)", [additive, sequential], ["178.50", "186.78"])
    # Identical geology and headline reserves, distinct permit evidence.
    # Opening the project costs $2M today in either case. Grant effective by
    # year 2 enables 2 Mst at $3/st net cash in year 2. A failed grant does not.
    granted_cash = [-2, 0, 2 * 3]
    denied_cash = [-2, 0, 0]
    run("PERMIT MASK (USD M)", [present_value(granted_cash, rate), present_value(denied_cash, rate)],
        ["2.96", "-2.00"])

    # Common incremental service obligation, all values in USD millions.
    # Cash is contracted/secured in this synthetic exhibit only.
    no_action = [0]
    expand = [-12, 0, 5, 5, 5, 5, 2]
    acquire = [-20, 6, 6, 6, 6, 3]
    greenfield_success = [-3, 0, 0, -21, 8, 8, 8, 8, 4]
    greenfield_failure = [-3]
    terminal = [-8, 3, 3, 3, 3, 2]
    rail_yard = [-15, 0, 0, 6, 6, 6, 6, 4]
    greenfield = (F(".6") * present_value(greenfield_success, rate)
                  + F(".4") * present_value(greenfield_failure, rate))
    values = [present_value(cash, rate)
              for cash in (no_action, expand, acquire, terminal, rail_yard)]
    values.insert(3, greenfield)
    run("CAPITAL OPTIONS (USD M)", values, ["0.00", "3.54", "0.88", "0.08", "2.75", "2.77"])
    assert values.index(max(values)) == 1
    run("EXPANSION VS RAIL (USD M)", [values[1] - values[-1]], ["0.77"])

    # USD millions, after-tax project NPV of 12 when viable and -8 otherwise.
    # A symmetric, 80%-accurate study updates both branches under equal priors.
    viable, nonviable, prior, accuracy = 12, -8, F(".5"), F(".8")
    without = max(0, prior * viable + (1 - prior) * nonviable)
    after_positive = accuracy * viable + (1 - accuracy) * nonviable
    after_negative = (1 - accuracy) * viable + accuracy * nonviable
    with_information = prior * (max(0, after_positive) + max(0, after_negative))
    gross_evsi = with_information - without
    run("DECISION (USD M)", [without, after_positive, after_negative, gross_evsi,
                            gross_evsi - F("1.5"), prior * viable - without],
        ["2.00", "8.00", "-4.00", "2.00", "0.50", "4.00"])
    assert -F(nonviable, viable - nonviable) == F(".4")

    # An observed checkpoint is insufficient: downstream accepted bytes may
    # exist even when the sender never got a receipt. Model, not FA execution.
    applied = {}

    def post(key, payload):
        if key in applied:
            return "already_recorded" if applied[key] == payload else "key_conflict"
        applied[key] = payload
        return "committed"

    assert post("slot:0", b"reviewed") == "committed"  # response is lost
    assert post("slot:0", b"recomputed") == "key_conflict"
    assert post("slot:0", b"reviewed") == "already_recorded"
    assert len(applied) == 1
    print("LOST-ACK MODEL: 1 recorded entry, exact retry resolves, changed bytes refuse")


if __name__ == "__main__":
    main()
