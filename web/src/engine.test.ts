/**
 * The engine in the page against answers the repository documents or works by hand:
 * README.md, crates/fquarry-verify/fixtures/known_answers and crates/fquarry-core/tests.
 */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { Op, Ops, Reply } from "./client/ops";
import { run } from "./client/wasi";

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
