/**
 * Runs the motion program off the main thread: frankensim's rigid bodies, linkages and contacts,
 * compiled from engine/motion. Each scene lays out the same plates and machines the page draws.
 */
import init, { gear, mesh, Survey, Truck, Works } from "../../engine/dist/motion";
import { BODY, CHUTES, DECK, DECKS, FEED, FEEDER, HOPPER, HOUSING, JAW, LEAN, leant, LIP, MAIN, PAN, PRODUCTS, SCREEN, TAIL, type Belt, type P3, type Slide } from "../figures/_plan";
import { ROCK_FACTS } from "../measured";
import { Fine, LEAST } from "../figures/_fine";
import type { Family } from "../figures/_stone";
import { again } from "./again";

export type Frame = Record<string, Float32Array> & { time: Float32Array };
export interface Scene {
  /** What the drawing needs before it can start. */
  first: Record<string, unknown>;
  run(seconds: number, input: Record<string, number>): Frame;
  /** Gives back the program's memory. */
  free?(): void;
}
type Turn = readonly [number, number, number, number];
const STILL: Turn = [1, 0, 0, 0];
const about = (axis: 0 | 1 | 2, a: number): Turn => {
  const q: [number, number, number, number] = [Math.cos(a / 2), 0, 0, 0];
  q[axis + 1] = Math.sin(a / 2);
  return q;
};
const times = (a: Turn, b: Turn): Turn => [
  a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
  a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
  a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
  a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
];
const f64 = (...a: (number | readonly number[])[]) => new Float64Array(a.flat() as number[]);
const place = (at: readonly number[], turn: Turn = STILL, grip = 0.5, drift: P3 = [0, 0, 0], spin = 0) => f64(at, turn, drift, spin, grip);

/** Teaches a world the stones. Returns the turn of each from its principal axes to its drawn ones. */
export function teach(works: Works, f: Family, balls: number) {
  const turns = f.corners.map((c, i) => [...works.shape(new Float64Array(c), new Uint32Array(f.rings[i]!), balls)]);
  for (const [parent, child, ...at] of f.pieces) {
    // Pieces are placed in the parent's drawn axes; the program wants its principal ones.
    const [p, c] = [turns[parent!]! as unknown as Turn, turns[child!]! as unknown as Turn];
    const inverse: Turn = [p[0], -p[1], -p[2], -p[3]];
    const v = times(times(inverse, [0, at[0]!, at[1]!, at[2]!]), p);
    works.piece(parent!, child!, f64([v[1], v[2], v[3]], times(inverse, c), at[7]!));
  }
  return turns;
}
const slab = (works: Works, s: Slide, frame = 0, grip = 0.5, crush = false) =>
  works.wall(frame, 0, f64(s.half), place(s.at, s.roll ? about(0, s.roll) : about(2, s.tilt), grip), crush);

/** A troughed belt with its skirts and pulleys. */
function lay(works: Works, b: Belt) {
  const d = [b.to[0] - b.from[0], b.to[1] - b.from[1], b.to[2] - b.from[2]] as const;
  const long = Math.hypot(...d);
  const along = d.map((v) => v / long) as unknown as P3;
  const flat = Math.hypot(along[0], along[2]);
  // Turn about y to the belt's bearing, then up its slope.
  const turn = times(about(1, Math.atan2(-along[2], along[0])), about(2, Math.atan2(along[1], flat)));
  const across = [-along[2] / flat, 0, along[0] / flat] as const;
  const up = [-along[0] * along[1] / flat, flat, -along[2] * along[1] / flat] as const;
  const at = (x: number, y: number, z: number) => [0, 1, 2].map((i) => b.from[i]! + along[i]! * x + up[i]! * y + across[i]! * z);
  const T = 0.05;
  works.wall(0, 0, f64(long / 2, T, b.flat), place(at(long / 2, -T, 0), turn, 0.72, [b.speed, 0, 0]), false);
  for (const s of [-1, 1]) {
    const [c, n] = [Math.cos(b.trough), Math.sin(b.trough)];
    const [y, z] = [(b.wing / 2) * n - T * c, b.flat + (b.wing / 2) * c + T * n];
    works.wall(0, 0, f64(long / 2, T, b.wing / 2), place(at(long / 2, y, s * z), times(turn, about(0, -s * b.trough)), 0.72, [b.speed, 0, 0]), false);
  }
  for (const [x, way] of [[long, 1], [0, 1]] as const) works.wall(0, 1, f64(b.pulley, b.flat + b.wing), place(at(x, 0.02 - b.pulley, 0), turn, 0.72, [0, 0, 0], (-way * b.speed) / b.pulley), false);
}
const shaker = (works: Works, m: typeof FEEDER | typeof SCREEN) =>
  works.shaker(f64(m.rest, m.mass, m.gyration, m.half, m.spring.wire, m.spring.mean, m.spring.turns, m.shafts[0], m.shafts[1], m.weight.mass, m.weight.at, m.stroke, m.power, m.rpm, "gears" in m ? 0 : 1));

/** Fine steps for the squeeze in the jaw, coarser ones for stones that only slide and fall. */
const [FINE, COARSE, HAND] = [0.00025, 0.001, 0.004];
/** Short tons an hour to kilograms a second. */
export const TPH = 907.18474 / 3600;
/** Stones pass from the crusher's world to the belts' as they leave the jaws. */
const GATE = JAW.shaft[1] - 1.72;
/** Hopper, feeder and jaw crusher, in a world of their own. */
export function mill(f: Family) {
  const front = new Works(FINE);
  // Crushing takes work from the shaft, as the same tests measured it.
  front.toil(ROCK_FACTS.work.value, ROCK_FACTS.edge.value, ROCK_FACTS.easier.value);
  const turns = teach(front, f, 12);
  const pan = shaker(front, FEEDER);
  slab(front, PAN, pan, 0.55);
  for (const z of [-1, 1]) slab(front, { at: [PAN.at[0], PAN.at[1] + 0.42, z * (PAN.half[2] + 0.02)], half: [PAN.half[0], 0.42, 0.02], tilt: PAN.tilt }, pan, 0.3);
  slab(front, { at: [-PAN.half[0] - 0.02, 0.5, 0], half: [0.02, 0.5, PAN.half[2]], tilt: 0 }, pan, 0.3);
  for (const h of [...BODY, ...HOPPER]) slab(front, h, 0, 0.35);

  const jaw = front.crusher(f64(JAW.shaft, JAW.throw, JAW.foot, JAW.seat, JAW.pitman, JAW.flywheels, JAW.gyration, JAW.power, JAW.rpm));
  const face = ([top, foot]: readonly (readonly [number, number])[], into: 1 | -1, shift: P3, frame: number) => {
    const [dx, dy] = [foot![0] - top![0], foot![1] - top![1]];
    const long = Math.hypot(dx, dy);
    const n = [(-dy / long) * into, (dx / long) * into] as const;
    // Solid behind the face, so that a crumb squeezed into it always comes out in front.
    const T = 0.3;
    slab(front, { at: [(top![0] + foot![0]) / 2 - n[0] * T + shift[0], (top![1] + foot![1]) / 2 - n[1] * T + shift[1], 0], half: [long / 2, T, JAW.half], tilt: Math.atan2(dy, dx) }, frame, ROCK_FACTS.grip.value, true);
  };
  face(JAW.fixed, 1, JAW.shaft, 0);
  face(JAW.moving, -1, [-JAW.throw, 0, 0], jaw);
  const [sx, sy] = JAW.shaft;
  for (const z of [-1, 1]) slab(front, { at: [sx - 0.8, sy - 0.4, z * (JAW.half + 0.2)], half: [0.95, 1.5, 0.2], tilt: 0 }, 0, 0.35);
  // The hood over the pitman and the apron behind the fixed jaw.
  slab(front, { at: [sx - 0.36, sy + 0.95, 0], half: [0.02, 0.62, JAW.half], tilt: 0 }, 0, 0.35);
  slab(front, { at: [sx - 1.45, sy + 0.36, 0], half: [0.16, 0.02, JAW.half], tilt: -0.12 }, 0, 0.35);
  const feed = front.pour(0, f64(FEED.area[0], FEED.area[1], FEED.speed), FEED.small, FEED.large, 0, f.whole - 1);

  front.sink(f64(-1e6, -1e6, -1e6), f64(1e6, 0.12, 1e6));
  return { front, feed, turns, out: () => front.take(f64(-3, 0, -2), f64(3, GATE, 2)) };
}
/** The main belt, the screen, its chutes and the four product belts. */
export function sorter(f: Family) {
  const back = new Works(COARSE);
  teach(back, f, 7);
  for (const s of Object.values(CHUTES).flat()) slab(back, s, 0, 0.38);
  lay(back, MAIN);
  const box = shaker(back, SCREEN);
  const on = (x: number, y: number, z: number, grip: number) => place([...leant(x, y), z], about(2, LEAN), grip);
  for (const d of DECKS) {
    back.wall(box, 2, f64(d.open, d.wire, DECK.long, DECK.wide, d.slot), on(0, d.y, 0, DECK.grip), false);
    for (const z of [-0.36, 0, 0.36]) back.wall(box, 0, f64(DECK.long, 0.025, 0.01), on(0, d.y - d.wire - 0.028, z, 0.5), false);
  }
  back.wall(box, 1, f64(HOUSING.r, DECK.wide), on(HOUSING.at[0], HOUSING.at[1], 0, ROCK_FACTS.grip.value), false);
  for (const z of [-1, 1]) back.wall(box, 0, f64(DECK.long + 0.1, 1.05, 0.02), on(0, 0.05, z * (DECK.wide + 0.02), 0.35), false);
  back.wall(box, 0, f64(0.02, (TAIL.lip - TAIL.foot) / 2, DECK.wide), on(TAIL.x, (TAIL.lip + TAIL.foot) / 2, 0, 0.35), false);
  back.wall(box, 0, f64((LIP.x[1] - LIP.x[0]) / 2, 0.012, DECK.wide - 0.02), on((LIP.x[0] + LIP.x[1]) / 2, LIP.y - 0.012, 0, 0.4), false);
  for (const b of PRODUCTS) {
    lay(back, b);
    const [x, , z] = b.to;
    back.sink(f64(x - 0.9, -1, z - 3), f64(x + 0.9, b.to[1] - 0.75, z - 0.25));
  }
  // Anything that jumps off is swept up, and not counted as product.
  back.sink(f64(-1e6, -1e6, -1e6), f64(1e6, 0.12, 1e6));
  return back;
}
export function plant(f: Family, settled?: Float32Array): Scene & { all(): Float32Array; fine: Fine } {
  const { front, feed, turns, out } = mill(f);
  const back = sorter(f);

  const fine = new Fine();
  /** What each belt had delivered by a time, in kilograms. */
  const scale: { time: number; mass: number[] }[] = [];
  const hand = (list: number[] | Float64Array | Float32Array) => {
    for (let i = 0; i < list.length; i += 15) {
      const s = list.slice(i, i + 15);
      if (s[0]! < 0) {
        scale.push({ time: s[1]!, mass: [...s.slice(2, 6)] });
        continue;
      }
      const to = s[3]! < GATE || s[2]! > 1.4 ? back : front;
      if (to === back && s[1]! < LEAST) {
        fine.took(s[3]!, s[1]!);
        continue;
      }
      to.stone(s[0]!, s[1]!, new Float64Array(s.slice(2)));
    }
  };
  if (settled) {
    const end = 1 + settled[0]! * 15;
    fine.load(settled.subarray(end));
    hand(settled.subarray(1, end));
  }
  if (!scale.length) scale.push({ time: 0, mass: [0, 0, 0, 0] });
  let time = 0;
  return {
    fine,
    first: { turns, timing: gear(FEEDER.gears.teeth, FEEDER.gears.module, Math.PI / 9, 0), pinion: gear(18, 0.008, Math.PI / 9, 0), wheel: gear(72, 0.008, Math.PI / 9, 0), mesh: [...mesh(18, 72, 0.008, Math.PI / 9, 0.09, 0)] },
    run(seconds, input) {
      front.rate(feed, input.feed! * TPH);
      for (let t = 0; t < seconds - 1e-9; t += HAND) {
        front.run(Math.round(HAND / FINE));
        for (let i = 0, b = front.breaks(); i < b.length; i += 5) fine.broke(b[i + 1]!, b[i + 3]!, f.fine[b[i + 4]!]!);
        fine.run(HAND);
        hand(out());
        back.run(Math.round(HAND / COARSE));
        time += HAND;
      }
      const now = [...back.weighed()];
      // Belt scales read the last twenty seconds.
      scale.push({ time, mass: [0, 1, 2, 3].map((i) => now[i * 2]! + fine.weighed[i]!) });
      while (scale.length > 2 && scale[0]!.time < time - 20) scale.shift();
      const [a, b] = [scale[0]!, scale.at(-1)!];
      const span = Math.max(b.time - a.time, 1e-6);
      return {
        time: new Float32Array([time]),
        front: front.stones(),
        back: back.stones(),
        jaw: new Float32Array(front.jaw()),
        shakes: new Float32Array([...front.shakes(), ...back.shakes()]),
        fine: new Float32Array(fine.show().flatMap((l) => [...l])),
        weighed: new Float32Array([...b.mass.map((m, i) => (m - a.mass[i]!) / span / TPH), now[8]!, span]),
      };
    },
    /**
     * How many rows of fifteen numbers follow: every stone in the line, then what the belt scales read lately.
     * After them, the fine rock. A later run starts from this.
     */
    all() {
      const every = [front, back].flatMap((w) => [...w.take(f64(-99, -99, -99), f64(99, 99, 99))]);
      hand(every);
      const end = scale.at(-1)!;
      // A reading has no shape. Its time and weights count back from now.
      const read = scale.flatMap((s) => [-1, s.time - end.time, ...s.mass.map((m, i) => m - end.mass[i]!), ...Array<number>(9).fill(0)]);
      return new Float32Array([(every.length + read.length) / 15, ...every, ...read, ...fine.save()]);
    },
  };
}

/** A truck that rolls up to a mark, brakes, and rocks on its springs. */
export interface Ride {
  /** Ten numbers for each axle and the engine's list, as `_tractor.ts` makes them. */
  axles: Float64Array;
  engine: Float64Array;
  fifth: number;
  /** Mass, distance back, height and radius of gyration of the truck, then of its trailer. */
  bodies: number[];
  /** Metres to the mark, and the speed it comes in at. */
  mark: number;
  speed: number;
}
/** How hard a driver brakes for a mark, m/s²: smartly, and with a loader waiting. */
const [SMART, EASY] = [2.7, 1.1];
/** A speed from which it can still stop there. */
const inTime = (left: number, ease: number) => Math.sqrt(1.6 * ease * Math.max(0, left));
export function ride(r: Ride): Scene {
  const truck = new Truck(r.axles, r.fifth, f64(r.bodies), r.engine);
  truck.roll(Math.min(r.speed, inTime(r.mark, SMART)));
  let time = 0;
  return {
    first: {},
    free: () => truck.free(),
    run(seconds, input) {
      const list = (name: string) => Object.keys(input).filter((k) => k.startsWith(name)).map((k) => input[k]!);
      const [axles, bodies] = [list("axle"), list("body")];
      if (axles.length) truck.axles(f64(axles));
      if (bodies.length) truck.carry(f64(bodies));
      truck.run(seconds, r.speed, r.mark - truck.state()[0]!, SMART);
      time += seconds;
      return { time: new Float32Array([time]), ride: new Float32Array(truck.state()) };
    },
  };
}

/** Trucks that come in light, stop to be loaded, and leave heavy, one behind another. */
export interface Trip {
  axles: Float64Array;
  engine: Float64Array;
  fifth: number;
  light: number[];
  heavy: number[];
  /** Metres to the loader, or nothing for a truck that drives by, and metres until it is gone. */
  stop?: number;
  out: number;
  speed: number;
  /** Where it is when the scene opens, m. */
  start: number;
}
export function traffic(trips: Trip[]): Scene {
  const open = (t: Trip, from: number) => {
    const truck = new Truck(t.axles, t.fifth, f64(t.stop === undefined ? t.heavy : t.light), t.engine);
    truck.roll(t.stop === undefined ? t.speed : Math.min(t.speed, inTime(t.stop - from, EASY)));
    return truck;
  };
  const all = trips.map((t) => ({ t, truck: open(t, t.start), from: t.start, full: t.stop === undefined ? 1 : 0 }));
  let time = 0;
  return {
    first: {},
    free: () => all.forEach((c) => c.truck.free()),
    run(seconds, input) {
      time += seconds;
      const out: Record<string, Float32Array> = {};
      all.forEach((c, i) => {
        const { t } = c;
        // `full` is how much the loader has put in; the truck leaves once it is told to.
        const full = t.stop === undefined ? 1 : (input[`full${i}`] ?? 0);
        const go = t.stop === undefined || (input[`go${i}`] ?? 0) > 0;
        let at = c.from + c.truck.state()[0]!;
        if (at > t.out) {
          c.truck.free();
          c.truck = open(t, 0);
          [c.from, c.full, at] = [0, t.stop === undefined ? 1 : 0, 0];
        }
        if (Math.abs(full - c.full) > 1e-3 && at > 1) {
          c.full = full;
          c.truck.carry(f64(t.light.map((v, k) => v + (t.heavy[k]! - v) * full)));
        }
        c.truck.run(seconds, t.speed, t.stop === undefined || go ? Infinity : t.stop - at, EASY);
        const s = new Float32Array(c.truck.state());
        s[0] = s[0]! + c.from;
        out[`truck${i}`] = s;
      });
      return { time: new Float32Array([time]), ...out } as Frame;
    },
  };
}

/** A bench of rock cut into the pieces it will break into, and the holes that will throw them. */
export interface Blast {
  family: Family;
  at: P3[];
  size: number[];
  /** The hole that throws each piece, and where the holes are: x and z. */
  hole: number[];
  holes: [number, number][];
  /** Height of the bench, and the walls the shot leaves: left, right and back. */
  high: number;
  walls: [number, number, number];
  /** Pounds in each hole, joules that throw rock for each kilogram of it, and the second each hole goes off. */
  charge: number;
  heave: number;
  fired: number[];
}
export function blast(b: Blast): Scene {
  const works = new Works(COARSE);
  const turns = teach(works, { ...b.family, pieces: [] }, 10);
  works.wall(0, 0, f64(70, 1, 45), place([-7, -1, 14], STILL, 0.65), false);
  const [left, right, back] = b.walls;
  const mid = (left + right) / 2;
  works.wall(0, 0, f64((right - left) / 2, b.high / 2, 1), place([mid, b.high / 2, back - 1], STILL, 0.6), false);
  for (const x of [left - 1, right + 1]) works.wall(0, 0, f64(1, b.high / 2, -back / 2 - 0.4), place([x, b.high / 2, back / 2 - 0.4], STILL, 0.6), false);
  const heavy = b.holes.map((_, i) => b.size.reduce((sum, s, k) => sum + (b.hole[k] === i ? 2650 * s ** 3 : 0), 0));
  const speed = heavy.map((m) => Math.sqrt((2 * b.heave * b.charge * 0.4536) / m));
  // A piece starts once the shock has gone out to the face and come back and the gas has got behind it.
  const lots = (k: number) => ((Math.sin(k * 127.1 + 311.7) * 43758.5453) % 1 + 1) % 1;
  const waiting = b.at
    .map((at, k) => {
      const [hx, hz] = b.holes[b.hole[k]!]!;
      return { k, when: b.fired[b.hole[k]!]! + 0.004 + 0.003 * Math.hypot(at[0] - hx, at[2] - hz) };
    })
    .sort((p, q) => p.when - q.when);
  let time = 0;
  let next = 0;
  return {
    first: { turns },
    run(seconds) {
      let left = Math.round(seconds / COARSE);
      while (left > 0) {
        while (next < waiting.length && waiting[next]!.when <= time) {
          const { k } = waiting[next++]!;
          const [x, y, z] = b.at[k]!;
          const i = b.hole[k]!;
          const up = y / b.high;
          const v = speed[i]! * (0.55 + 0.45 * Math.sin(Math.PI * Math.min(1, up * 1.05))) * (0.86 + 0.28 * lots(k));
          const vel = [v * (0.13 * (x - b.holes[i]![0]) + 0.12 * (lots(k + 900) - 0.5)), v * (0.16 + 0.3 * up), v];
          const spin = [0, 1, 2].map((a) => (lots(k * 3 + a + 1700) - 0.35) * 0.22 * v);
          // Put down a hair small, so that neighbours are not already pressing on each other.
          works.stone(k, b.size[k]! * 0.97, f64([x, y, z], turns[k]!, vel, spin));
        }
        const go = next < waiting.length ? Math.min(left, Math.max(1, Math.ceil((waiting[next]!.when - time) / COARSE))) : left;
        works.run(go);
        time += go * COARSE;
        left -= go;
      }
      return { time: new Float32Array([time]), stones: works.stones() };
    },
    free: () => works.free(),
  };
}

/** A survey drone, the places it flies to in turn, its cruising speed and the wind, in metres and m/s. */
export interface Flight {
  /** What it is made of, as SPEC() in _craft.ts lists it. */
  craft: Float64Array;
  start: P3;
  way: P3[];
  cruise: number;
  wind: P3;
}
export function survey(f: Flight): Scene {
  const craft = new Survey(f.craft, ...f.start);
  let time = 0;
  let next = 0;
  return {
    first: {},
    free: () => craft.free(),
    run(seconds) {
      const [x, y, z] = craft.state() as unknown as P3;
      const to = f.way[next]!;
      if (Math.hypot(to[0] - x, to[1] - y, to[2] - z) < 2.2) next = (next + 1) % f.way.length;
      // The mean wind: the program makes the gusts.
      craft.run(seconds, f64(f.way[next]!), f.cruise, f64(f.wind));
      time += seconds;
      return { time: new Float32Array([time]), drone: new Float32Array(craft.state()), leg: new Float32Array([next]) };
    },
  };
}

type Make = (spec: never) => Scene;
const SCENES: Record<string, Make> = {
  plant: (s: { family: Family; settled?: Float32Array }) => plant(s.family, s.settled),
  truck: ride,
  traffic,
  blast,
  survey,
};
export { COARSE, FINE, HAND, init, Survey, Truck, Works, f64, place, slab, SCENES };

/** What the page asks of a scene: to start it, to move it on by some seconds, or to end it. */
interface Ask {
  key: number;
  url?: string;
  scene?: string;
  spec?: never;
  seconds?: number;
  input?: Record<string, number>;
  close?: boolean;
}
/**
 * Lets scenes take turns, since a blast asks for hundreds of steps at once. One that is starting goes first,
 * because the reader is looking at its empty place. Each scene still gets its own requests in order, and
 * shares nothing with the others, so whose turn it is changes no result.
 */
export function turns(serve: (ask: Ask) => Promise<void>) {
  const waiting = new Map<number, Ask[]>();
  const { port1, port2 } = new MessageChannel();
  let busy = false;
  return async (ask: Ask) => {
    // Nobody hears the steps of a scene that has ended.
    if (ask.close) waiting.delete(ask.key);
    waiting.set(ask.key, [...(waiting.get(ask.key) ?? []), ask]);
    if (busy) return;
    busy = true;
    while (waiting.size) {
      const [key, asks] = [...waiting].find(([, [first]]) => first!.scene) ?? waiting.entries().next().value!;
      waiting.delete(key);
      if (asks.length > 1) waiting.set(key, asks.slice(1));
      await serve(asks[0]!);
      // New requests come in between two steps.
      await new Promise<unknown>((go) => {
        port1.onmessage = go;
        port2.postMessage(0);
      });
    }
    busy = false;
  };
}

if (typeof document === "undefined" && typeof (globalThis as { Bun?: unknown }).Bun === "undefined") {
  const open = new Map<number, Scene>();
  let ready: Promise<unknown> | undefined;
  const take = turns(async (data) => {
    const { key } = data;
    try {
      if (data.scene) {
        ready ??= again(() => init({ module_or_path: data.url! }));
        // The next scene asks for the program anew.
        await ready.catch((error) => {
          ready = undefined;
          throw error;
        });
        const made = SCENES[data.scene]!(data.spec as never);
        open.set(key, made);
        return postMessage({ key, first: made.first });
      }
      if (data.close) {
        open.get(key)?.free?.();
        return void open.delete(key);
      }
      const scene = open.get(key);
      if (!scene) return;
      const t = performance.now();
      const frame = scene.run(data.seconds!, data.input ?? {});
      postMessage({ key, frame, ms: performance.now() - t }, { transfer: Object.values(frame).map((a) => a.buffer) });
    } catch (error) {
      postMessage({ key, error: String(error) });
    }
  });
  self.onmessage = ({ data }: MessageEvent<Ask>) => void take(data);
}
