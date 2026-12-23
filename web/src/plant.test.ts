/**
 * The crushing line as it is laid out, and the rock that is too fine to follow stone by stone: slopes and
 * gaps against what a plant needs, and masses that must come out as they went in.
 */
import { expect, test } from "bun:test";
import * as THREE from "three";
import { toCreasedNormals } from "three/examples/jsm/utils/BufferGeometryUtils.js";
import { turns } from "./client/motion-worker";
import { crown, spread } from "./figures/_bed";
import { Fine, passes, SPLIT } from "./figures/_fine";
import { CHUTES, COURSES, DECK, DECKS, FEED, HOP, HOPPER, leant, LIP, MAIN, PAD, PAN, PARKED, PRODUCTS, raised, SCREEN, SPOUT, TAIL, TRUCK, type Slide, upFloor } from "./figures/_plan";
import { rise, WALL } from "./figures/_hauler";
import { creased } from "./figures/_parts";
import { HAULER_FACTS } from "./measured";

const near = (got: number, want: number, share: number) => {
  if (Math.abs(got - want) > Math.abs(want) * share) throw Error(`${got} is not within ${share * 100}% of ${want}`);
};

/* ---------- The layout ---------- */
const deg = 180 / Math.PI;
const ends = (s: Slide) => [-1, 1].map((k) => [s.at[0] + k * s.half[0] * Math.cos(s.tilt), s.at[1] + k * s.half[0] * Math.sin(s.tilt)] as const);
const box = (x: number, y: number) => leant(x, y).map((v, i) => SCREEN.rest[i]! + v) as [number, number];
const slopes = [...CHUTES.off.slice(0, 3), ...CHUTES.under.slice(0, 2)];

test("rock slides on every chute: each falls 35 degrees or more", () => {
  for (const s of slopes) {
    const [a, b] = ends(s) as [readonly [number, number], readonly [number, number]];
    const fall = Math.atan(Math.abs((b[1] - a[1]) / (b[0] - a[0]))) * deg;
    expect(fall).toBeGreaterThanOrEqual(35);
  }
});

test("each chute's lip stands over its belt, inside the skirts and above them", () => {
  [0, 1, 2, 3, 3].forEach((k, i) => {
    const lip = ends(slopes[i]!).reduce((a, b) => (a[1] < b[1] ? a : b));
    expect(Math.abs(lip[0] - PRODUCTS[k]!.from[0])).toBeLessThan(0.3);
    const skirt = CHUTES.skirts[k * 2]!;
    expect(lip[1]).toBeGreaterThan(skirt.at[1] + skirt.half[1]);
  });
});

test("the shaking box clears every fixed plate", () => {
  // Its corners, and the ends of its decks, are 4 cm or more from the chutes.
  const corners = [box(-DECK.long, TAIL.foot), box(DECK.long, TAIL.foot), ...DECKS.map((d) => box(DECK.long, d.y))];
  for (const s of slopes) {
    const [a, b] = ends(s) as [readonly [number, number], readonly [number, number]];
    for (const [x, y] of corners) {
      const t = Math.min(1, Math.max(0, ((x - a[0]) * (b[0] - a[0]) + (y - a[1]) * (b[1] - a[1])) / ((b[0] - a[0]) ** 2 + (b[1] - a[1]) ** 2)));
      expect(Math.hypot(x - a[0] - t * (b[0] - a[0]), y - a[1] - t * (b[1] - a[1])) - s.half[1]).toBeGreaterThan(0.04);
    }
  }
});

test("the main belt rises no steeper than crushed stone rides", () => {
  expect(Math.atan2(MAIN.to[1] - MAIN.from[1], MAIN.to[0] - MAIN.from[0]) * deg).toBeLessThanOrEqual(18);
  // The feed lip is under the head pulley's nose, clear of it and near enough that no stone slips between.
  const lip = box(LIP.x[0], LIP.y);
  const gap = Math.hypot(lip[0] - MAIN.to[0], lip[1] - (MAIN.to[1] + 0.02 - MAIN.pulley)) - MAIN.pulley;
  expect(gap).toBeGreaterThan(0.05);
  expect(gap).toBeLessThan(0.16);
});

test("with its body all the way up, the truck's tail clears the ground by what the brochure prints", () => {
  const under = raised(TRUCK.lip, HAULER_FACTS.most.value / deg)[1] - TRUCK.brow;
  expect(Math.abs(under - HAULER_FACTS.clear.value)).toBeLessThan(0.01);
  // It is held lower than that, and no lower than loose rock needs to slide on a plate of the grip the physics gives it.
  expect(TRUCK.held * deg).toBeLessThan(HAULER_FACTS.most.value);
  expect(Math.tan(SPOUT.slope)).toBeGreaterThan(0.35 * 1.15);
});

test("the truck stands on the pad with its wheels short of the edge and its tail over the hopper", () => {
  expect(PARKED[1]).toBeCloseTo(COURSES * 0.61, 9);
  expect(PARKED[0] + HAULER_FACTS.tire.value).toBeLessThan(WALL - 0.62);
  const [a, b] = ends(HOPPER[0]!) as [readonly [number, number], readonly [number, number]];
  const top = a[1] > b[1] ? a : b;
  expect(SPOUT.x).toBeGreaterThan(top[0]);
  expect(SPOUT.y - TRUCK.brow).toBeGreaterThan(top[1] + 0.05);
  // The hopper opens wider than the body, and its gate is more than three of the largest stones high.
  expect(HOP.neck + HOP.top - HOP.bend).toBeGreaterThan(HAULER_FACTS.outside.value / 2 + 0.3);
  expect(HOP.gate - (6 + PAN.at[1] + PAN.half[1])).toBeGreaterThan(3 * FEED.large);
});

test("stones come loose inside the body, clear of its floor", () => {
  const [low, high] = FEED.area;
  expect(Math.max(-low[2], high[2]) + FEED.large / 2).toBeLessThan(SPOUT.half);
  for (const x of [low[0], high[0]]) {
    const s = (SPOUT.x - x) / Math.cos(SPOUT.slope);
    expect(low[1] - upFloor(s)[1]).toBeGreaterThan(FEED.large / 2);
    expect(s).toBeLessThan(Math.hypot(TRUCK.lip[0] - TRUCK.heel[0], TRUCK.lip[1] - TRUCK.heel[1]));
  }
});

test("the fill is level where the truck drives, and stays off the plant's floor", () => {
  for (let x = -40; x <= -30; x += 1) expect(Math.abs(rise(x, -2) - PAD)).toBeLessThan(0.05);
  for (let x = -7; x <= 22; x += 0.5) for (let z = -2.7; z <= 2.7; z += 0.3) expect(rise(x, z)).toBeLessThanOrEqual(0);
  // The road up to it climbs one in ten, which a loaded haul truck takes in stride.
  expect((rise(-50, -2) - rise(-60, -2)) / 10).toBeCloseTo(0.1, 6);
});

/* ---------- Fine rock ---------- */
/** Share of a broken stone that is too fine to follow. */
const REST = 1 - SPLIT.pieces.reduce((a, b) => a + b, 0);

test("the share that passes a sieve is what the crushing tests measured", () => {
  // Mean of the two granites at 12.7, 1.7 and 0.075 mm, and between sieves in between.
  near(passes(0.0127 / 0.036), 0.1698, 1e-9);
  near(REST, 0.1698, 1e-9);
  near(passes(0.0017 / 0.036), 0.0526, 1e-9);
  near(passes(0.000075 / 0.036), 0.0092, 1e-9);
  const mid = passes(0.009 / 0.036);
  expect(mid).toBeGreaterThan(0.10255);
  expect(mid).toBeLessThan(0.1698);
  expect(passes(2)).toBe(1);
  let last = 1;
  for (let r = 1.2; r > 1e-5; r *= 0.93) {
    expect(passes(r)).toBeLessThanOrEqual(last);
    last = passes(r);
  }
});

test("fine rock comes off the belts to the gram, and no sooner than a belt can bring it", () => {
  const fine = new Fine();
  let first = Infinity;
  for (let t = 0; t < 120; t += 0.02) {
    // A stone of 300 mm every second for the first minute.
    if (t < 60 && Math.floor(t) !== Math.floor(t - 0.02)) fine.broke(4.4, 0.3, REST);
    fine.run(0.02);
    if (first === Infinity && fine.weighed.some((v) => v > 0)) first = t;
  }
  near(fine.made, 60 * 2678 * 0.027 * REST, 0.02);
  near(fine.weighed.reduce((a, b) => a + b, 0), fine.made, 1e-9);
  expect(fine.held()).toBe(0);
  const long = (b: typeof MAIN) => Math.hypot(b.to[0] - b.from[0], b.to[1] - b.from[1], b.to[2] - b.from[2]);
  expect(first).toBeGreaterThan((long(MAIN) - 2.5) / MAIN.speed + (long(PRODUCTS[3]!) - 1.2) / PRODUCTS[3]!.speed);
});

test("in between, what is made is what is weighed and what is still in the line", () => {
  const fine = new Fine();
  for (let i = 0; i < 1500; i++) {
    if (i % 40 === 0) fine.broke(4.4, 0.2 + (i % 7) * 0.04, REST);
    fine.run(0.02);
    if (i % 100 === 0) near(fine.held() + fine.weighed.reduce((a, b) => a + b, 0), fine.made, 1e-9);
  }
  const again = new Fine();
  again.load(new Float32Array(fine.save()));
  near(again.held(), fine.held(), 1e-6);
  const due = fine.held();
  for (let i = 0; i < 1500; i++) again.run(0.02);
  near(again.weighed.reduce((a, b) => a + b, 0), due, 1e-6);
  // What fell through every deck is what the crushing tests say is under the finest of them. The rest rides over one.
  const under = [0, 0, 0];
  let whole = 0;
  for (let i = 0; i < 1500; i += 40) {
    const edge = 0.2 + (i % 7) * 0.04;
    DECKS.forEach((d, k) => (under[k]! += 2678 * edge ** 3 * Math.min(REST, passes(d.open / edge))));
    whole += 2678 * edge ** 3 * REST;
  }
  near(again.made, due, 1e-6);
  near(fine.made, whole, 1e-3);
  const all = new Fine();
  for (let i = 0; i < 3000; i++) {
    if (i < 1500 && i % 40 === 0) all.broke(4.4, 0.2 + (i % 7) * 0.04, REST);
    all.run(0.02);
  }
  [whole - under[0]!, under[0]! - under[1]!, under[1]! - under[2]!, under[2]!].forEach((kg, k) => near(all.weighed[k]!, kg, 0.01));
});

test("a bed's cross-section holds the area it is given, and lies in the trough", () => {
  for (const [flat, trough] of [[0.2, 0.5585], [0.17, 0.5585], [0.17, 0.0001]] as const) {
    for (const area of [0.0005, 0.004, 0.0089, 0.03, 0.08]) {
      const half = spread(area, flat, trough);
      const floor = (u: number) => Math.max(0, Math.abs(u) - flat) * Math.tan(trough);
      let sum = 0;
      const n = 4000;
      for (let i = 0; i < n; i++) {
        const u = (((i + 0.5) / n) * 2 - 1) * half;
        const deep = crown(u, half, flat, trough) - floor(u);
        expect(deep).toBeGreaterThan(-1e-9);
        sum += (deep * 2 * half) / n;
      }
      near(sum, area, 1e-4);
      near(crown(half, half, flat, trough) + 1, floor(half) + 1, 1e-9);
    }
  }
});

test("the quick way to smooth a part's bends gives the numbers three gives", () => {
  const profile = [[0.05, -0.2], [0.3, -0.2], [0.32, -0.18], [0.32, 0.1], [0.12, 0.2], [0.05, 0.2]].map(([r, y]) => new THREE.Vector2(r, y));
  const forms = [() => new THREE.LatheGeometry(profile, 48), () => new THREE.CylinderGeometry(0.018, 0.018, 0.013, 6), () => new THREE.TorusKnotGeometry(4, 1.3, 90, 12), () => new THREE.BoxGeometry(2, 0.004, 1, 5, 2, 5).toNonIndexed()];
  for (const form of forms) {
    for (const bend of [0.4, 0.7, 1.2]) expect(creased(form(), bend).getAttribute("normal").array).toEqual(toCreasedNormals(form(), bend).getAttribute("normal").array);
  }
});

test("a scene that asks far ahead doesn't hold up the others", async () => {
  const done: string[] = [];
  const names = ["", "blast", "plant", "truck"];
  const take = turns(async (a) => {
    done.push(`${names[a.key]} ${a.scene ? "starts" : a.close ? "ends" : a.seconds}`);
    // The plant starts, and the truck ends, while the blast has hundreds of steps to go.
    if (done.length === 2) for (const ask of [{ key: 2, seconds: 1 }, { key: 2, seconds: 2 }]) void take(ask);
    if (done.length === 5) void take({ key: 1, close: true });
  });
  void take({ key: 1, scene: "blast" });
  for (let i = 1; i <= 330; i++) void take({ key: 1, seconds: i });
  const all = take({ key: 3, seconds: 1 });
  void take({ key: 3, close: true });
  void take({ key: 2, scene: "plant" });
  await all;
  for (let i = 0; i < 50; i++) await new Promise((go) => setTimeout(go));
  expect(done).toEqual(["blast starts", "plant starts", "blast 1", "truck ends", "plant 1", "plant 2", "blast ends"]);
});

test("a stone too small to follow is weighed whole, on the fines belt", () => {
  const fine = new Fine();
  let mass = 0;
  for (let i = 0; i < 2500; i++) {
    if (i < 500 && i % 5 === 0) {
      const edge = 0.012 + (i % 8) * 0.0048;
      fine.took(3, edge);
      mass += 2678 * edge ** 3;
    }
    fine.run(0.02);
  }
  near(fine.made, mass, 1e-9);
  near(fine.weighed[3]!, mass, 1e-9);
  expect(fine.held()).toBe(0);
});
