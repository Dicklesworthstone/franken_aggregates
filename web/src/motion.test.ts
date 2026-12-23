/**
 * The motion program against answers worked by hand: free fall, levers, unbalanced weights, gear
 * geometry and what goes in coming out. It is the same frankensim build that the page loads.
 */
import { beforeAll, expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { mesh, strength } from "../engine/dist/motion";
import { crushed } from "../engine/sieve";
import { f64, FINE, HAND, init, mill, place, plant, slab, survey, teach, TPH, traffic, Truck, Works } from "./client/motion-worker";
import { SPEC } from "./figures/_craft";
import { passes, SPLIT } from "./figures/_fine";
import { FEED, FEEDER, FULL, JAW, KIN, LEAN, PRODUCTS, SCREEN, TAIL } from "./figures/_plan";
import { corners, family, trim, weigh } from "./figures/_stone";
import { axleMass, axles, engine, told, under } from "./figures/_tractor";
import { ROCK_FACTS } from "./measured";

const dist = join(import.meta.dir, "../engine/dist");
beforeAll(async () => void (await init({ module_or_path: readFileSync(join(dist, "motion_bg.wasm")) })));

const G = 9.81;
const near = (got: number, want: number, share: number) => {
  if (Math.abs(got - want) > Math.abs(want) * share) throw Error(`${got} is not within ${share * 100}% of ${want}`);
};
const kin = family(KIN.seed, KIN.whole, SPLIT);
/** A world with one kind of stone in it. */
function yard(dt = 0.0005) {
  const works = new Works(dt);
  teach(works, { ...kin, pieces: [] }, 10);
  return works;
}
const put = (works: Works, size: number, at: number[], v = [0, 0, 0]) => works.stone(0, size, f64(at, [1, 0, 0, 0], v, [0, 0, 0]));
const at = (works: Works, i = 0) => [...works.stones().subarray(i * 11 + 3, i * 11 + 6)] as [number, number, number];

test("a stone falls as far as gravity takes it", () => {
  const works = yard();
  put(works, 0.4, [0, 50, 0], [3, 0, 0]);
  works.run(2000);
  const [x, y] = at(works);
  near(50 - y, G / 2, 0.01);
  near(x, 3, 0.01);
});

test("every kind of stone comes to rest on a plate and stays there", () => {
  for (let kind = 0; kind < KIN.whole; kind++) {
    const works = yard();
    slab(works, { at: [0, -0.5, 0], half: [5, 0.5, 5], tilt: 0 });
    works.stone(kind, 0.3, f64([0, 1, 0], [1, 0, 0, 0], [0, 0, 0], [0, 0, 0]));
    works.run(8000);
    const [x, y, z] = at(works);
    works.run(2000);
    const later = at(works);
    expect(Math.hypot(later[0] - x, later[1] - y, later[2] - z)).toBeLessThan(0.002);
    // Its middle is no nearer the plate than its nearest face, and no higher than its farthest corner.
    const solid = kin.solids[kind]!;
    const faces = solid.map(([a, b, c]) => {
      const [u, v] = [[0, 1, 2].map((k) => b![k]! - a![k]!), [0, 1, 2].map((k) => c![k]! - a![k]!)] as [number[], number[]];
      const n = [u[1]! * v[2]! - u[2]! * v[1]!, u[2]! * v[0]! - u[0]! * v[2]!, u[0]! * v[1]! - u[1]! * v[0]!];
      return (n[0]! * a![0] + n[1]! * a![1] + n[2]! * a![2]) / Math.hypot(...n);
    });
    expect(y / 0.3).toBeGreaterThan(Math.min(...faces) - 0.01);
    expect(y / 0.3).toBeLessThan(Math.max(...solid.flat().map((p) => Math.hypot(...p))));
  }
});

test("a belt brings every kind of stone to its own speed", () => {
  for (let kind = 0; kind < KIN.whole; kind++) {
    const works = yard();
    works.wall(0, 0, f64(40, 0.05, 1), place([0, -0.05, 0], undefined, 0.7, [1.75, 0, 0]), false);
    works.stone(kind, 0.12, f64([-30, 0.12, 0], [1, 0, 0, 0], [0, 0, 0], [0, 0, 0]));
    works.run(8000);
    const from = at(works)[0];
    works.run(2000);
    near(at(works)[0] - from, 1.75, 0.02);
  }
});

test("a stone breaks at its strength, and its pieces and crumbs weigh what it did", () => {
  // Broch and Franklin: a 50 mm core of 8 MPa rock takes 20 kN.
  near(strength(0.05), 20000, 0.001);
  const parents = new Set(kin.pieces.map(([parent]) => parent!));
  expect(kin.pieces.filter(([parent]) => parent === 0).length).toBe(SPLIT.pieces.length);
  for (const parent of parents) near(kin.pieces.filter(([p]) => p === parent).reduce((sum, p) => sum + p[9]! ** 3, 0), 1 - kin.fine[parent]!, 1e-6);
  // The crushing tests left this much of a stone under half an inch.
  near(kin.fine[0]!, passes(0.0127 / ROCK_FACTS.edge.value), 1e-9);
});

test("a stone that falls on another breaks it only if the blow brings the energy to", () => {
  const size = 0.33;
  // Splitting takes strength squared over twice the stiffness, which is fifty strengths to its size: J/kg.
  // The weakest stones split at three quarters of the strength.
  const takes = (0.75 ** 2 * strength(size * 1.24) * size) / 100 / (2680 * size ** 3);
  const struck = (speed: number) => {
    let broke = 0;
    for (let kind = 0; kind < KIN.whole; kind++) {
      const works = new Works(FINE);
      teach(works, kin, 10);
      slab(works, { at: [0, -0.5, 0], half: [5, 0.5, 5], tilt: 0 });
      // Jaws elsewhere: only a world that has some crushes anything.
      slab(works, { at: [90, 0, 0], half: [0.1, 0.1, 0.1], tilt: 0 }, 0, 0.4, true);
      works.stone(kind, size, f64([0, 0.3, 0], [1, 0, 0, 0], [0, 0, 0], [0, 0, 0]));
      works.run(2000);
      works.stone(kind, size, f64([0.02, 1.1, 0.01], [1, 0, 0, 0], [0, -speed, 0], [0, 0, 0]));
      // It is there within an eighth of a second.
      works.run(1200);
      broke += works.breaks().length / 5;
    }
    return broke;
  };
  expect(3.5 ** 2 / 2).toBeLessThan(0.7 * takes);
  expect(struck(3.5)).toBe(0);
  expect(20 ** 2 / 2).toBeGreaterThan(10 * takes);
  expect(struck(20)).toBeGreaterThan(KIN.whole - 1);
}, 900_000);

test("woven wire holds every stone that is too wide for it, whichever way it lands", () => {
  const works = yard(0.001);
  const open = 0.1;
  works.wall(0, 2, f64(open, 0.012, 3, 3), place([0, 0, 0]), false);
  // Least width of each solid over a sphere of directions. No turn gets it through a narrower hole.
  const ways = Array.from({ length: 1500 }, (_, i) => {
    const [y, a] = [1 - (2 * i + 1) / 3000, i * 2.399963];
    return [Math.sqrt(1 - y * y) * Math.cos(a), y, Math.sqrt(1 - y * y) * Math.sin(a)] as const;
  });
  const wide = kin.solids.map((solid) => {
    const c = corners(solid);
    return Math.min(...ways.map((w) => {
      const d = c.map((p) => p[0]! * w[0] + p[1]! * w[1] + p[2]! * w[2]);
      return Math.max(...d) - Math.min(...d);
    }));
  });
  const spot = (i: number) => [((i % 7) - 3) * 0.7 + 0.05, 0.4, (Math.floor(i / 7) - 3) * 0.7 + 0.05];
  wide.slice(0, 41).forEach((w, i) => works.stone(i, (open * 1.12) / w, f64(spot(i), [1, 0, 0, 0], [0, 0, 0], [3, 1, 2])));
  works.stone(0, (open * 0.45) / wide[0]!, f64([-2.4, 0.4, 2.51], [1, 0, 0, 0], [0, 0, 0], [0, 0, 0]));
  works.run(2500);
  const list = works.stones();
  const under = [...Array(list.length / 11).keys()].filter((i) => list[i * 11 + 4]! < 0);
  // Only the small one has gone through.
  expect(under.map((i) => list[i * 11]!)).toEqual([41]);
});

test("a small stone caught under a big one is not shot out", () => {
  const works = yard(0.001);
  slab(works, { at: [0, -0.5, 0], half: [9, 0.5, 9], tilt: 0 });
  put(works, 0.05, [0, 0.04, 0]);
  put(works, 0.5, [0.02, 1.1, 0.01], [0, -3, 0]);
  let before = new Map<number, number[]>();
  for (let i = 0; i < 1500; i++) {
    works.run(1);
    const now = new Map<number, number[]>();
    const list = works.stones();
    for (let k = 0; k < list.length; k += 11) now.set(list[k]!, [...list.subarray(k + 3, k + 6)]);
    for (const [id, p] of now) {
      const q = before.get(id);
      if (q) expect(Math.hypot(p[0]! - q[0]!, p[1]! - q[1]!, p[2]! - q[2]!) / 0.001).toBeLessThan(6.5);
    }
    before = now;
  }
});

test("a plate and a roller push out what is pressed into them, however deep", () => {
  for (const roller of [false, true]) {
    const works = yard();
    if (roller) works.wall(0, 1, f64(0.25, 1), place([0, -0.25, 0], undefined, 0.5), false);
    else slab(works, { at: [0, -0.3, 0], half: [1, 0.3, 1], tilt: 0 });
    // Six centimetres in, far past where its small contact spheres have their middles.
    const size = 0.08;
    const thin = Math.min(...kin.solids[0]!.flat().map((p) => Math.hypot(...p))) * size;
    put(works, size, [0, thin - 0.06, 0]);
    let low = 0;
    for (let i = 0; i < 40; i++) {
      works.run(10);
      low = Math.min(low, at(works)[1]);
    }
    expect(low).toBeGreaterThan(thin - 0.07);
    // It is let out at a quarter of a metre a second, so by now it is clear.
    works.run(400);
    expect(at(works)[1]).toBeGreaterThan(0.02);
  }
});

test("cut rock keeps its volume", () => {
  const whole = kin.solids[0]!;
  const top = trim(whole, [0, 1, 0], 0.1);
  const rest = trim(whole, [0, -1, 0], -0.1);
  near(weigh(top).volume + weigh(rest).volume, weigh(whole).volume, 1e-6);
  expect(corners(whole).length).toBeGreaterThan(8);
});

/** Lets a shaken box settle, then reads its motion at its shafts' own speed: cosine and sine parts, across and up. */
function shaken(m: typeof FEEDER, shafts: readonly (readonly [number, number])[], single: boolean) {
  const works = new Works(0.00025);
  works.shaker(f64(m.rest, m.mass, m.gyration, m.half, m.spring.wire, m.spring.mean, m.spring.turns, shafts[0]!, shafts[1]!, m.weight.mass, m.weight.at, m.stroke, m.power, m.rpm, single ? 1 : 0));
  // Four seconds for the wobble of starting up to die away.
  works.run(16000);
  const seen: number[][] = [];
  // Ten whole turns.
  for (let i = 0; i < Math.round((10 * 60) / m.rpm / 0.00025); i++) {
    works.run(1);
    seen.push([...works.shakes()]);
  }
  const part = (k: number, f: (a: number) => number) => (seen.reduce((s, r) => s + r[k]! * f(r[3]!), 0) * 2) / seen.length;
  const [across, up] = [0, 1].map((k) => [part(k, Math.cos), part(k, Math.sin)] as [number, number]) as [[number, number], [number, number]];
  // An unbalanced weight on soft springs: its mass times its radius over the whole mass, a little more for the springs.
  const all = m.mass + (single ? 1 : 2) * m.weight.mass;
  const rate = (8 * 79.3e9 * m.spring.wire ** 4) / (8 * m.spring.mean ** 3 * m.spring.turns) / all;
  const w2 = ((m.rpm * 2 * Math.PI) / 60) ** 2;
  const free = ((single ? 1 : 2) * m.weight.mass * m.weight.at) / all;
  return { seen, across, up, want: [(free * w2) / (w2 - 0.65 * rate), (free * w2) / (w2 - rate)] as const };
}

test("the feeder's stroke is what its weights give", () => {
  const { seen, across, up, want } = shaken(FEEDER, FEEDER.shafts, false);
  near(Math.hypot(...across), Math.cos(FEEDER.stroke) * want[0], 0.04);
  near(Math.hypot(...up), Math.sin(FEEDER.stroke) * want[1], 0.04);
  // The timing gears hold the shafts to equal and opposite angles.
  for (const s of seen) expect(Math.abs(s[3]! + s[4]!)).toBeLessThan(0.002);
});

test("one unbalanced shaft shakes a box in a circle", () => {
  const { across, up, want } = shaken(FEEDER, [[0, 0], [0, 0]], true);
  near(Math.hypot(...across), want[0], 0.04);
  near(Math.hypot(...up), want[1], 0.04);
  // A quarter turn apart: neither moves while the other is fastest.
  const inStep = (across[0] * up[0] + across[1] * up[1]) / (Math.hypot(...across) * Math.hypot(...up));
  expect(Math.abs(inStep)).toBeLessThan(0.05);
});

test("the gears are a pair that can run together", () => {
  const [contact, apart, angle, ratio] = [...mesh(18, 72, 0.008, Math.PI / 9, 0.09, 0)] as [number, number, number, number];
  expect(contact).toBeGreaterThan(1.6);
  expect(contact).toBeLessThan(1.8);
  near(apart, (0.008 * (18 + 72)) / 2, 1e-9);
  near(angle, Math.PI / 9, 1e-9);
  near(Math.abs(ratio), 18 / 72, 1e-9);
  expect(ratio).toBeLessThan(0);
  // Six teeth of this shape would be cut away at the root.
  expect(() => mesh(6, 72, 0.008, Math.PI / 9, 0.09, 0)).toThrow();
});

test("an empty crusher holds its speed, and its toggle holds the jaw", () => {
  const works = new Works(0.00025);
  works.crusher(f64(JAW.shaft, JAW.throw, JAW.foot, JAW.seat, JAW.pitman, JAW.flywheels, JAW.gyration, JAW.power, JAW.rpm));
  works.run(8000);
  const rated = (JAW.rpm * 2 * Math.PI) / 60;
  const [gapX, gapY] = [JAW.foot[0] + JAW.throw - JAW.seat[0], JAW.foot[1] - JAW.seat[1]];
  for (let i = 0; i < 1100; i++) {
    works.run(1);
    const [shaft, speed, pitman] = [...works.jaw()] as [number, number, number];
    near(speed, rated, 0.04);
    const [c, s] = [Math.cos(pitman), Math.sin(pitman)];
    const foot = [JAW.throw * Math.cos(shaft) + c * JAW.foot[0] - s * JAW.foot[1], JAW.throw * Math.sin(shaft) + s * JAW.foot[0] + c * JAW.foot[1]];
    expect(Math.abs(Math.hypot(foot[0]! - JAW.seat[0], foot[1]! - JAW.seat[1]) - Math.hypot(gapX, gapY))).toBeLessThan(0.0002);
  }
});

/**
 * With its chamber kept full, the jaw makes the sizes that the 6 in chart gives. The chart does not say how full its
 * crushers were. Fed at the plant's rate the chamber is part full, and what comes out is coarser, by up to 13 points.
 */
test("a full crusher makes the sizes its chart gives", () => {
  // Eight seconds to fill it, then forty that count, as `engine/measure.ts` does for the page. Ten are too few: the
  // stones' shapes differ in the last digits between machines, and ten seconds were off by 5.4 points on one, 8 on another.
  for (const [, chart, here] of crushed(kin, true, 8, 40).sizes) expect(Math.abs(here - chart)).toBeLessThan(8);
}, 900_000);

test("the crusher breaks rock without stalling, jamming a crumb in a jaw or flinging one", () => {
  const { front, feed, out } = mill(kin);
  front.rate(feed, FULL.feed * TPH);
  let [passed, least, work] = [0, Infinity, 0];
  let before = new Map<number, number[]>();
  const broke = { jaws: 0, elsewhere: 0 };
  // Rock first has to come through the hopper and along the feeder. From the first break, half a minute of a real one.
  let left = Infinity;
  for (let i = 0; i < 60 / HAND && left > 0; i++) {
    front.run(Math.round(HAND / FINE));
    for (let k = 0, o = out(); k < o.length; k += 15) passed += 2680 * o[k + 1]! ** 3;
    for (let k = 0, b = front.breaks(); k < b.length; k += 5) {
      broke[b[k]! > JAW.shaft[0] + JAW.fixed[0][0] ? "jaws" : "elsewhere"]++;
      passed += 2680 * b[k + 3]! ** 3 * kin.fine[b[k + 4]!]!;
    }
    if (left === Infinity && broke.jaws) left = Math.round(30 / HAND);
    if (left < Infinity) [work, left] = [work + front.jaw()[3]! * HAND, left - 1];
    least = Math.min(least, front.jaw()[1]!);
    const now = new Map<number, number[]>();
    const list = front.stones();
    for (let k = 0; k < list.length; k += 11) now.set(list[k]!, [...list.subarray(k + 3, k + 6)]);
    for (const [id, p] of now) {
      const q = before.get(id);
      // Nothing here falls further than three and a half metres.
      if (q) expect(Math.hypot(p[0]! - q[0]!, p[1]! - q[1]!, p[2]! - q[2]!) / HAND).toBeLessThan(9);
    }
    before = now;
  }
  expect(left).toBe(0);
  expect(least * (30 / Math.PI)).toBeGreaterThan(JAW.rpm * 0.8);
  expect(passed).toBeGreaterThan(1000);
  // Crushing takes work, and at this feed no more than the motor is rated for.
  expect(work / 30).toBeGreaterThan(0.2 * JAW.power);
  expect(work / 30).toBeLessThan(JAW.power);
  // It is the jaws that break the rock, and not its fall onto the feeder.
  expect(broke.elsewhere).toBeLessThan(0.1 * broke.jaws);
  // No stone's middle is inside either jaw. The moving one swings by twice its throw.
  const past = ([[x0, y0], [x1, y1]]: typeof JAW.fixed | typeof JAW.moving, dx: number, dy: number) => dx - (x0 + ((dy - y0) / (y1 - y0)) * (x1 - x0));
  for (const [x, y] of before.values()) {
    const [dx, dy] = [x! - JAW.shaft[0], y! - JAW.shaft[1]];
    if (dy > JAW.fixed[0][1] || dy < JAW.fixed[1][1]) continue;
    expect(past(JAW.fixed, dx, dy)).toBeGreaterThan(-0.03);
    if (dx < 0.3) expect(past(JAW.moving, dx, dy)).toBeLessThan(0.03 + 2 * JAW.throw);
  }
}, 900_000);

test("a standing truck puts its weight on its axles by the law of the lever", () => {
  // One body of 12 t, its middle a third of the way back between two axles 6 m apart.
  const truck = new Truck(axles([{ at: 0, kind: "steer", rating: 12000 }, { at: 6, kind: "drive", rating: 20000 }]), 0, f64(12000, 2, 1.4, 1.9), engine());
  truck.run(4, 0, 0, 1);
  const s = told(truck.state(), 2);
  near(s.axles[0]!.load, (12000 * (2 / 3) + axleMass("steer")) * G, 0.03);
  near(s.axles[1]!.load, (12000 / 3 + axleMass("drive")) * G, 0.03);
  truck.free();
});

test("a loaded semi stops on its mark, and pulls away through its gears", () => {
  const at = [0, 3.35, 4.57, 14.33, 15.55];
  const load = [5700, 0.95, 1.2, 1.5, 26700, 5.85, 1.95, 3.7];
  const scene = traffic([{ axles: axles(under("semi", at)), engine: engine(), fifth: 3.96, light: load, heavy: load, stop: 60, out: 400, speed: 8, start: 0 }]);
  const look = () => told(frame.truck0!, 5);
  let frame = scene.run(0.1, { full0: 1, go0: 0 });
  let hardest = 0;
  let slip = 0;
  for (let t = 0; t < 25; t += 0.1) {
    const was = look().speed;
    frame = scene.run(0.1, { full0: 1, go0: 0 });
    hardest = Math.max(hardest, (was - look().speed) / 0.1);
    slip = Math.max(slip, ...look().axles.map((a) => Math.abs(a.slip)));
  }
  expect(Math.abs(look().gone - 60)).toBeLessThan(0.3);
  expect(Math.abs(look().speed)).toBeLessThan(0.01);
  expect(hardest).toBeLessThan(2);
  expect(slip).toBeLessThan(0.2);
  const gears = new Set<number>();
  for (let t = 0; t < 20; t += 0.1) {
    frame = scene.run(0.1, { full0: 1, go0: 1 });
    gears.add(look().gear);
  }
  expect(gears.size).toBeGreaterThan(3);
  near(look().speed, 8, 0.05);
  scene.free?.();
}, 900_000);

test("the drone reaches the places it is sent and holds its speed", () => {
  const flight = survey({ craft: SPEC(), start: [0, 40, 0], way: [[60, 40, 0], [60, 40, 25], [0, 40, 25]], cruise: 9, wind: [1.5, 0, 1] });
  let legs = 0;
  let last = 0;
  let fastest = 0;
  let before = [0, 40, 0];
  for (let i = 0; i < 1500; i++) {
    const { drone, leg } = flight.run(0.02, {});
    const p = [...drone!.subarray(0, 3)];
    fastest = Math.max(fastest, Math.hypot(p[0]! - before[0]!, p[2]! - before[2]!) / 0.02);
    before = p;
    expect(Math.abs(p[1]! - 40)).toBeLessThan(2.5);
    if (leg![0] !== last) [last, legs] = [leg![0]!, legs + 1];
  }
  expect(legs).toBeGreaterThanOrEqual(3);
  expect(fastest).toBeLessThan(11.5);
  expect(fastest).toBeGreaterThan(7);
});

/**
 * The line as the page opens it: how many rows, then a row for each stone with its shape, size, place, turn, speed
 * and spin, then rows without a shape for what the belt scales read lately, then the fine rock.
 */
const opening = () => {
  expect(existsSync(join(dist, "plant.bin"))).toBe(true);
  const file = readFileSync(join(dist, "plant.bin"));
  const all = new Float32Array(file.buffer, file.byteOffset, file.byteLength / 4);
  return { all, rows: all.subarray(1, 1 + all[0]! * 15) };
};

test("no rock lies still under the screen", () => {
  const belt = PRODUCTS[3]!;
  const s = opening().rows;
  let [still, riding] = [0, 0];
  for (let i = 0; i < s.length; i += 15) {
    if (s[i]! < 0) continue;
    const [kg, x, y, z] = [2680 * s[i + 1]! ** 3, s[i + 2]!, s[i + 3]!, s[i + 4]!];
    if (Math.abs(x - belt.from[0]) < 0.45 && z < -1 && z > -7) riding += kg;
    const [dx, dy] = [x - SCREEN.rest[0], y - SCREEN.rest[1]];
    const under = dy * Math.cos(LEAN) - dx * Math.sin(LEAN) < TAIL.foot;
    if (under && Math.abs(dx) < 2.1 && Math.abs(z) < 0.79 && Math.hypot(s[i + 9]!, s[i + 10]!, s[i + 11]!) < 0.15) still += kg;
  }
  // A dammed chute held 22 s of what the belt under it carries.
  expect(riding).toBeGreaterThan(0);
  expect(still).toBeLessThan((3 * riding * belt.speed) / 6);
});

test("what the hopper is fed comes off the four belts", () => {
  const { all, rows: settled } = opening();
  const line = plant(kin, all);
  type Frame = ReturnType<typeof line.run>;
  const belts = (f: Frame) => [...f.weighed!.subarray(0, PRODUCTS.length)];
  const total = (f: Frame) => belts(f).reduce((a, b) => a + b, 0);
  /** Kilograms off the belts and on the floor since the line was settled. The scales tell what passed in their window. */
  const passed = (f: Frame) => {
    const opened = f.time![0]! - f.weighed![5]!;
    let [nearest, then] = [Infinity, 0];
    for (let i = 0; i < settled.length; i += 15) {
      const off = Math.abs(settled[i + 1]! - opened);
      if (settled[i]! < 0 && off < nearest) [nearest, then] = [off, settled.subarray(i + 2, i + 6).reduce((a, b) => a + b, 0)];
    }
    expect(nearest).toBeLessThan(0.01);
    return then + total(f) * f.weighed![5]! * TPH + f.weighed![4]!;
  };
  const held = (f: Frame) => {
    let kg = line.fine.held();
    for (const s of [f.front!, f.back!]) for (let i = 0; i < s.length; i += 11) kg += 2680 * s[i + 2]! ** 3;
    return kg;
  };
  const first = line.run(0.5, { feed: FULL.feed });
  const before = held(first);
  // The page opens on this reading.
  near(total(first), FULL.feed, 0.2);
  let last = first;
  for (let t = 0; t < 12; t += 0.5) last = line.run(0.5, { feed: FULL.feed });
  near(total(last), FULL.feed, 0.2);
  for (const each of belts(last)) expect(each).toBeGreaterThan(0.05 * FULL.feed);
  // Every kilogram fed is off the belts, on the floor or still in the line. Rock is fed a whole stone at a time.
  const missing = 12 * FULL.feed * TPH - (passed(last) - passed(first)) - (held(last) - before);
  expect(Math.abs(missing)).toBeLessThan(1.05 * 2680 * FEED.large ** 3);
  // No machine or chute lets more than one part in a hundred fall beside it.
  expect(last.weighed![4]! - first.weighed![4]!).toBeLessThan(0.01 * 12 * FULL.feed * TPH);
  // Working out these seconds took 580 s on a Mac with a load of 390, so the limit leaves room for that.
}, 900_000);
