"""Bounded B4 decision counterexamples. All fixtures are synthetic."""
from fractions import Fraction as Q
from math import comb, exp, factorial, isclose, log


def haul(distance, payload, stop_hours=Q(1, 2)):
    round_trip_miles = 2 * distance
    return (Q(11, 10) * round_trip_miles
            + 50 * (Q(round_trip_miles, 40) + stop_hours)) / payload


def bridge_gross(axles, span_ft):
    formula = 500 * (Q(span_ft * axles, axles - 1) + 12 * axles + 36)
    return min(80_000, 500 * round(formula / 500))


def mmc_wait(arrivals, service_rate, servers):
    offered_load = Q(arrivals, service_rate)
    utilization = offered_load / servers
    assert utilization < 1
    tail = offered_load**servers / (factorial(servers) * (1 - utilization))
    p_wait = tail / (sum(offered_load**k / factorial(k)
                         for k in range(servers)) + tail)
    return p_wait / (servers * service_rate - arrivals)


def probability_at_raise(beta):
    return 1 / (1 + exp(-(log(4) - beta * 0.5)))


def sign_gate_probability(p):
    return sum(comb(30, k) * p**k * (1 - p)**(30 - k)
               for k in range(20, 31))


def main():
    # A: lower posted weight makes the physically shorter lane more expensive.
    assert bridge_gross(5, 44) == 75_500
    assert bridge_gross(5, 51) == 80_000
    shorter = haul(20, 18)
    longer = haul(25, 25)
    assert shorter == Q(119, 18) and longer == Q(57, 10) < shorter
    print(f"A: 20 mi/18 st = ${float(shorter):.4f}/st; 25 mi/25 st = ${float(longer):.2f}/st")

    # A/B: unconstrained nearest source A is cheaper but supplies at most 50 st.
    outcomes = [(20 * a + 23 * (80 - a), a, 80 - a) for a in range(51)]
    assert min(outcomes) == (1690, 50, 30)
    print(f"A/B: infeasible static A=80 st; feasible optimum USD,A st,B st={min(outcomes)}")

    # B: a shared co-product row changes the qualified supply bound.
    joint = [(Q(3, 5) * feed, feed) for feed in range(11)
             if Q(2, 5) * feed <= 2]
    assert max(joint) == (3, 5)
    print(f"B: coarse-only capacity=6 st; exact joint coarse/feed st={max(joint)}")

    # C: same status-quo aggregate sales and ASP, opposite response to a raise.
    history = (0.8 * 100, 18)
    for beta in (0.05, 2):
        retained_volume = 100 * probability_at_raise(beta)
        lift = 8.5 * retained_volume - 8 * history[0]
        assert (lift > 0) == (beta < 1)
        print(f"C: historical st/USD per st={history}, beta={beta}/(USD/st), "
              f"raised sales={retained_volume:.3f} st, contribution change=${lift:.2f}")

    # FA-1: contribution uses captured haul savings and the marginal yield value.
    slope = Q(47, 250)
    boundary = (50 + 2 / slope) / 2
    raised_boundary = (50 + Q(3, 2) / slope) / 2
    queue_boundary = (50 + (2 + Q(1, 3)) / slope) / 2
    assert haul(25, 25) - haul(25, 25, Q(1, 3)) == Q(1, 3)
    assert 18 + longer == Q(237, 10)
    assert boundary == Q(1425, 47)
    print(f"FA-1: customer A/B = $23.70/$25.70 per st; boundaries mi "
          f"{float(boundary):.4f}, raise {float(raised_boundary):.4f}, "
          f"passed-through wait savings {float(queue_boundary):.4f}")

    yield_ceiling = 20_000 * 12
    queue_ceiling = 1_080_000 * Q(1, 3)
    price_ceiling = 1_200_000 * Q(1, 2)
    price_slope = 1_200_000 * Q(17, 2)
    assert (yield_ceiling, queue_ceiling, price_ceiling) == (240_000, 360_000, 600_000)
    assert price_ceiling - price_slope * Q(3, 100) == 294_000
    assert price_ceiling - price_slope * Q(1, 10) == -420_000
    print(f"FA-1: yield/queue/price ceilings USD yr {yield_ceiling}/{queue_ceiling}/{price_ceiling}")
    for alternative in (0, yield_ceiling, queue_ceiling):
        loss = (price_ceiling - alternative) / price_slope
        print(f"FA-1: price beats USD {alternative}/yr only below {float(loss)*100:.4f}% lost volume")

    margin = Q(12) * 10_000
    queue_capture_low = Q(1, 2) * queue_ceiling
    assert queue_capture_low > margin
    assert price_ceiling - price_slope * Q(1, 10) < 0 < price_ceiling
    # Independent ranges for yield and queue overlap when capture can be low.
    assert Q(1, 4) * queue_ceiling < yield_ceiling
    print("D: queue dominates restricted yield with >=50% capture; "
          "price unresolved at 0–10% loss; wider yield/capture overlaps")

    wait_minutes = 60 * mmc_wait(18, 10, 2)
    assert wait_minutes == Q(486, 19)
    print(f"Queue: M/M/2 wait {float(wait_minutes):.4f} min; "
          f"variability multiplier 1.5 => {float(wait_minutes * Q(3, 2)):.4f} min approx")

    null = sign_gate_probability(0.5)
    power = sign_gate_probability(0.75)
    false_approval_bound = 1 - 0.05**(1 / 299)
    assert null < 0.05 and power > 0.80 and false_approval_bound < 0.01
    assert isclose(20_000 / 4_000 * 12, 60)
    print(f"Gates: P(>=20/30|p=.50)={null:.5f}, P(>=20/30|p=.75)={power:.5f}; "
          f"0/299 one-sided 95% upper bound={false_approval_bound:.5f}")


if __name__ == "__main__":
    main()
