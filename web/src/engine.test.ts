/**
 * The engine in the page against answers the repository documents or works by hand:
 * README.md, crates/fquarry-verify/fixtures/known_answers and crates/fquarry-core/tests.
 */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { sealedRequest, span, SUBJECTS, WHEN } from "./client/forecasts";
import { BOOK, filingRequest, roadRequest, SUITES, truckRequest } from "./client/open";
import type { Op, Ops, Reply } from "./client/ops";
import { run } from "./client/wasi";
import { tape } from "./forecasts";

const module = new WebAssembly.Module(readFileSync(join(import.meta.dir, "../engine/dist/engine.wasm")));
const ask = async <K extends Op>(op: K, q: object = {}) => JSON.parse(await run(module, JSON.stringify({ op, ...q }))) as Reply<K>;
async function data<K extends Op>(op: K, q: object = {}): Promise<Ops[K]> {
  const r = await ask(op, q);
  if (!r.ok) throw Error(JSON.stringify(r));
  return r.data;
}
const slate = (caps: number[], hours = 2000) => data("slate", { caps, hours });
const k = (...v: number[]) => v.map((x) => x * 1000);

test("a weighed ticket splits into exact stone and water", async () => {
  expect(await data("ticket", { wet: 25, moisture: "0.06" })).toEqual({ dry: "23.500", water: "1.500", dry_tonnes: "21.31884139" });
});

test("the plant slate matches the fixture's five cases", async () => {
  const a = await slate(k(300, 250, 150, 300));
  expect([a.profit, a.hour[0], a.gap]).toEqual(["4607692", "0.00", "0"]);
  expect(Number(a.hours[2])).toBeGreaterThan(311);
  const b = await slate(k(300, 250, 300, 300));
  expect([b.profit, b.hour[0]]).toEqual(["5156796", "1763.59"]);
  const c = await slate(k(9000, 9000, 9000, 9000));
  expect([c.profit, c.hour[0]]).toEqual(["5700000", "2850.00"]);
  const d = await slate(k(300, 250, 300, 50));
  expect([d.profit, d.hour[0], d.ton[3]]).toEqual(["4631311", "1712.62", "-1.00"]);
});

test("a hand-picked plan is scored by the same rules, and never beats the solver", async () => {
  const caps = k(300, 250, 150, 300);
  const best = await slate(caps);
  const same = await data("plan", { caps, hours: 2000, t1: "1230.769230769", t2: "457.875457875" });
  expect(Math.abs(Number(same.profit) - Number(best.profit))).toBeLessThan(2);
  // 1,000 h each way, by hand: 317,600 premium, 192,400 intermediate, 201,000 sand, 163,000 base, 920,000 fed.
  // 3,600,000 + 1,539,200 + 1,500,000 + 652,000 − 8,800 − 102,000 − 2,760,000 = 4,420,400.
  const even = await data("plan", { caps, hours: 2000, t1: 1000, t2: 1000 });
  expect(even).toEqual({ profit: "4420400", produced: ["317600", "192400", "201000", "163000"], overflow: ["17600", "0", "51000", "0"] });
  expect((await ask("plan", { caps, hours: 2000, t1: 1500, t2: 600 })).ok).toBe(false);
});

test("more crusher behind a full screen is not more stone", async () => {
  expect(await data("bottleneck", { old: 600, new: 750, screen: 520, line: 500, hours: 1800 })).toEqual({ gain_tph: "20", gain: "36000", naive: "270000" });
});

test("two holes ten milliseconds apart: timing scatter decides", async () => {
  // 250 ft allows 25 lb and 300 ft allows 36 lb inside any 8 ms.
  const at = (distance: number, scatter: string) => ask("shot", { distance, charge: 60, scatter, times: ["0", "10"] });
  const near = await at(300, "0.5");
  expect(near.ok && near.data.limit).toBe("36.0");
  const tight = await at(500, "0.5");
  const loose = await at(500, "1.5");
  expect(tight.ok && [tight.data.limit, tight.data.worst, tight.data.refusal]).toEqual(["82.6", "60.0", null]);
  expect(loose.ok && [loose.data.worst, loose.data.refusal?.code]).toEqual(["120.0", "FQUARRY-REF-815"]);
});

test("the pile check matches TALLY-01's shape", async () => {
  const q = { made: 100000, made_sd: 1500, ticket_wet: 92000, moisture: 0, moisture_sd: 0, scale_rel: "0.001", pile_sd: 3000 };
  const small = await data("pile", { ...q, gap: 2000 });
  expect([small.p.slice(0, 5), small.agrees, small.power]).toEqual(["0.551", true, "0.0246"]);
  expect(small.detectable).toBe("11467");
  const large = await data("pile", { ...q, gap: 12000 });
  expect([large.p, large.agrees]).toEqual(["0.000348", false]);
});

test("moisture, not the scale, is most of the shipping error", async () => {
  const r = await data("pile", { made: 100000, made_sd: 1500, ticket_wet: 96842, moisture: "0.05", moisture_sd: "0.008", scale_rel: "0.001", pile_sd: 3000, gap: 2000 });
  expect(Number(r.ship_sd)).toBeGreaterThan(700);
});

test("two failing lots can blend into one that passes, but sand equivalent never averages", async () => {
  const r = await data("blend", { tons_a: 50000, tons_b: 50000, fines_a: "0.05", fines_b: "0.20", low: "0.10", high: "0.15" });
  expect([r.fines, r.qualifies, r.sellable, r.average?.code]).toEqual(["0.12500", true, "100000", "FQUARRY-REF-115"]);
  expect((await data("blend", { tons_a: 0, tons_b: 50000, fines_a: "0.05", fines_b: "0.20", low: "0.10", high: "0.15" })).qualifies).toBe(false);
});

test("the cheaper gate loses once the truck is paid", async () => {
  // KA-AGG-01: $120/h and 25 tons; 1.4 h and 2.0 h round trips.
  const r = await data("reach", {
    speed: 40, fixed_h: "0.4", truck_rate: 120, payload: 25,
    sources: [{ gate: 18, miles: [20000] }, { gate: 16, miles: [32000] }],
  });
  expect(r.sources.map((s) => [s.cents[0], s.cycle_h])).toEqual([[2472, "1.400"], [2560, "2.000"]]);
});

test("the average price rises while every price falls", async () => {
  const r = await data("mix", {
    before: [{ tons: 80000, price: 15, cost: 10 }, { tons: 20000, price: 25, cost: 23 }],
    after: [{ tons: 20000, price: 14, cost: 10 }, { tons: 80000, price: 24, cost: 23 }],
  });
  expect([r.before.asp, r.after.asp, r.before.contribution, r.after.contribution, r.change]).toEqual(["17.00", "22.00", "440000", "160000", "-280000"]);
  expect(r.like_for_like).toBe("-1.00");
});

test("a test is worth its price only before the deadline and below the break-even", async () => {
  const q = { gain: 200, loss: 1200, accuracy: "0.95" };
  const at = (o: object) => data("evidence", { ...q, ...o });
  const buy = await at({ cost: 50 });
  expect([buy.buy, buy.value, buy.ceiling, buy.with.pass, buy.with.fail, buy.authority]).toEqual([true, "90", "140", "act", "wait", false]);
  expect([(await at({ cost: 140 })).buy, (await at({ cost: 141 })).value]).toEqual([false, "-1"]);
  expect([(await at({ cost: 50, late: true })).buy, (await at({ cost: 50, late: true })).value]).toEqual([false, "-50"]);
});

test("the planted exploits are caught, and escape when the detectors are off", async () => {
  const on = (await data("exploits", {})).probes;
  const off = (await data("exploits", { detectors_off: true })).probes;
  expect([on.length, on.filter((p) => p.escaped).length, on.filter((p) => p.disabled).length]).toEqual([20, 0, 1]);
  expect(off.filter((p) => p.escaped).length).toBe(20);
});

test("sixty clean runs still allow a five percent failure rate", async () => {
  expect(Number((await data("clean", { runs: 60 })).bound)).toBeCloseTo(0.0487, 4);
  expect(Number((await data("clean", { runs: 298 })).bound)).toBeGreaterThan(0.01);
  expect(Number((await data("clean", { runs: 299 })).bound)).toBeLessThan(0.01);
});

test("a desk is refused for the yard's ceiling, a stale read, a hold, a revoked mandate and another world", async () => {
  const q = { desk: "dispatch", ceiling: 80, mandate: 70, used_yard: 0, used_desk: 0, tons: 60 };
  const code = async (o: object) => {
    const r = await ask("desk", { ...q, ...o });
    return r.ok ? "admitted" : r.refusal?.code ?? r.error;
  };
  expect(await code({})).toBe("admitted");
  expect(await code({ used_yard: 60, tons: 30 })).toBe("FQUARRY-REF-304");
  expect(await code({ tons: 71 })).toBe("FQUARRY-REF-304");
  expect(await code({ twist: "stale" })).toBe("FQUARRY-REF-302");
  expect(await code({ twist: "hold" })).toBe("FQUARRY-REF-305");
  expect(await code({ twist: "revoked" })).toBe("FQUARRY-REF-303");
  expect(await code({ twist: "reality" })).toBe("FQUARRY-REF-301");
});

test("the same rail option is worth more or less by how much a site makes", async () => {
  // TWIN-A1: public records cannot tell 20,000 tons from 40,000, and the answer flips at 29,000.
  const r = await data("rail", { outputs: [20000, 29000, 30000, 40000], order: 35000, yard: 35000, saving: 3, cost: 18000 });
  expect(r.values).toEqual(["27000", "0", "-3000", "-18000"]);
});

test("a bad request is an error, never a number", async () => {
  expect((await ask("slate", { caps: [1, 2], hours: 3 })).ok).toBe(false);
  expect((await ask("ticket", { wet: "1e9", moisture: 0 })).ok).toBe(false);
});

test("the bridge rule sets what a semi may carry, and one more pound is refused", async () => {
  // 23 CFR 658.17: 80,000 lb gross, and 500(LN/(N-1) + 12N + 36) for each run of axles.
  const full = await data("truck", truckRequest("semi", 32, 4));
  expect([full.gross, full.payload, full.wet, full.dry, full.water, full.loads, full.legal]).toEqual([80000, 50000, "25.00", "24.00", "1.00", 95, true]);
  const outer = full.groups.find((g) => g.from === 0 && g.to === 4)!;
  expect([Number(outer.span), outer.load, outer.limit]).toEqual([51, 80000, 80000]);
  const short = await data("truck", truckRequest("semi", 18, 4));
  expect([short.gross, short.loads]).toEqual([71000, 116]);
  const over = await data("truck", truckRequest("semi", 32, 4, 50001));
  expect([over.legal, over.groups.some((g) => g.load > g.limit)]).toEqual([false, true]);
});

test("four rounded figures in Vulcan's report leave a window of 24,444 tons", async () => {
  const printed = await data("filing", filingRequest([0, 0, 0, 0]));
  expect([printed.fits, printed.width_tons]).toEqual([true, "24444"]);
  // By hand: revenue of $4,985.35M at $21.985 a ton is the floor, and cash profit of $2,568.35M at $11.325 is the ceiling.
  expect(printed.joint!.map((v) => Math.round(Number(v) * 1e6))).toEqual([226761428, 226785872]);
  expect((await data("filing", filingRequest([0, 0, 1, 0]))).fits).toBe(false);
});

test("a mile of road is priced state by state, and each has a reach", async () => {
  const r = await data("road", roadRequest(1, 20, [28.87, 9.23, 49.54]));
  expect([Number(r.tons).toFixed(0), r.states.map((s) => Number(s.gate).toFixed(2))]).toEqual(["2268", ["26.19", "8.37", "44.94"]]);
  expect(r.states.map((s) => Math.round(Number(s.stone)))).toEqual([59412, 18994, 101948]);
  expect(r.states.map((s) => Math.round(Number(s.reach)))).toEqual([136, 38, 239]);
});

test("the ledger refuses the oversale, books a double-click once, and every forgery is caught", async () => {
  const book = await data("ledger", { opening: BOOK.opening, events: BOOK.events });
  expect(book.log.map((e) => e.outcome)).toEqual(["booked", "booked", "refused", "booked", "same"]);
  expect(book.log[2]!.refusal?.code).toBe("FQUARRY-REF-304");
  expect(book.checker).toEqual({ ok: true, free: "1000", reserved: "8975", physical: "9975" });
  const forged = await Promise.all([1, 2, 3].map((effort) => data("ledger", { opening: BOOK.opening, events: BOOK.events, edit: 0, to: 600, effort })));
  expect(forged.map((f) => (f.checker.ok ? "missed" : f.checker.code))).toEqual(["FQUARRY-REF-232", "FQUARRY-REF-232", "FQUARRY-REF-233"]);
});

test("a sealed forecast is scored for any outcome, and one changed digit is refused", async () => {
  const at = async (id: string, outcome: number) => {
    const r = await data("forecast", sealedRequest(tape[id]!, outcome));
    return [r.baseline, r.penalty, r.baseline_penalty, r.lead];
  };
  // Worked out from the committed files with Python's fractions, by the sum over pairs of values.
  expect(await at("rl-agg-03.wpu1321.2026-12", 564000)).toEqual(["564390", "396", "390", -1]);
  expect(await at("rl-agg-03.wpu1321.2026-12", 560000)).toEqual(["564390", "3157", "4390", 1]);
  expect(await at("rl-agg-02.stone.us.2026q4", 400000)).toEqual(["375000", "12977", "25000", 1]);
  expect(await at("rl-agg-02.stone.tx.2027q1", 60000)).toEqual(["47300", "10605", "12700", 1]);
  expect(await at("rl-agg-01.vmc.shipments.2027q1", 540)).toEqual(["500", "17", "40", 1]);
  expect(await at("rl-agg-05.msha.hours.2027q1", 23200000)).toEqual(["23139030", "409784", "60970", -1]);
  const stone = await data("forecast", sealedRequest(tape["rl-agg-02.stone.us.2026q4"]!, 0));
  expect(stone.stones.map((v) => Number(v) / 1000)).toEqual([364, 366, 370, 371, 371, 371, 371, 375, 377, 377, 379, 379, 383, 386, 393, 394, 394, 394, 401, 420]);
  // b3sum of the commitment as it is stored.
  expect(stone.seal).toBe("6059dec0291bcbee53ca1f843be5577dfc1f43f1dc4ca0f7fba0d877b54a1ed9");
  const picks = Object.values(SUBJECTS).flatMap((s) => WHEN[s.when].map(([t]) => ({ s, id: s.id(t) })));
  expect(picks.map((p) => p.id).sort()).toEqual(Object.keys(tape));
  for (const { s, id } of picks) {
    const forged = await ask("forecast", sealedRequest(tape[id]!, 0, true));
    expect([id, forged.ok, !forged.ok && forged.refusal?.code, !forged.ok && forged.refusal?.exit]).toEqual([id, false, "FQUARRY-REF-308", 8]);
    // The slider covers every stone and the rule of thumb, and stops only at values it can name.
    const odds = await data("forecast", sealedRequest(tape[id]!, 0));
    const { lo, hi, start } = span(s, odds);
    const all = [...odds.stones, odds.baseline].map(Number);
    expect([id, odds.stones.length, lo < Math.min(...all), hi > Math.max(...all), lo < start && start < hi, [lo, hi, start].map((v) => v % s.step)]).toEqual([id, 20, true, true, true, [0, 0, 0]]);
  }
});

test("the bench runs every suite the page draws, and notices a changed last digit", async () => {
  const bench = new WebAssembly.Module(readFileSync(join(import.meta.dir, "../engine/dist/bench.wasm")));
  const suite = async (q: object) => {
    const r = JSON.parse(await run(bench, JSON.stringify({ op: "bench", ...q }))) as Reply<"bench">;
    if (!r.ok) throw Error(JSON.stringify(r));
    return r.data;
  };
  for (const [id, , cases, faults] of SUITES) {
    const got = await suite({ suite: id });
    expect([id, got.cases.length, got.faults.length, [...got.cases, ...got.faults].filter((c) => !c.ok)]).toEqual([id, cases, faults, []]);
  }
  const spoiled = await suite({ suite: "int_num", spoil: "int-t-01" });
  expect(spoiled.cases.filter((c) => !c.ok).map((c) => c.id)).toEqual(["int-t-01"]);
}, 30_000);
