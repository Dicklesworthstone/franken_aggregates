/**
 * Runs the twin's machines on the built motion program and keeps what they did, for the page and the tests
 * that hold them against published figures (`src/twin.ts`).
 *
 *   bun engine/measure.ts                       every part, side by side
 *   bun engine/measure.ts <loader|truck|drone|ground|solver|jaw>   one part, printed as JSON
 *
 * MOTION names another folder that holds motion.js and motion_bg.wasm.
 */
import { readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { CARRY, HIGH, type Hands, numbers, racked, seen, TIPPED } from "../src/figures/_digger";
import { SPEC } from "../src/figures/_craft";
import { Round } from "../src/figures/_round";
import { felt, lean, peak, Shake } from "../src/figures/_shake";
import { axleMass, type AxleSpec, axles, engine, told } from "../src/figures/_tractor";
import { OPEN } from "../src/client/open";
import { DRONE_FACTS as D, HOUSE_FACTS as H, LOADER_FACTS as L, SHAKE_FACTS as G, TRUCK_FACTS as T } from "../src/measured";
import type { Record_ } from "../src/twin";
import { behind, place, SINGLES, TESTS } from "../src/weaver";
import { init } from "../src/client/motion-worker";
import { SPLIT } from "../src/figures/_fine";
import { KIN } from "../src/figures/_plan";
import { family } from "../src/figures/_stone";
import { crushed } from "./sieve";

const dist = join(import.meta.dir, "dist");
const folder = resolve(process.env.MOTION ?? dist);
const program = () => new Bun.CryptoHasher("sha256").update(readFileSync(join(folder, "motion_bg.wasm"))).digest("hex").slice(0, 16);

/** The parts of the motion program that are used here. */
interface Works { loader(p: Float64Array): number; hands(h: Float64Array): void; run(steps: number): void; riding(): Float64Array }
interface Truck { roll(speed: number): void; slam(seconds: number): void; state(): Float64Array }
interface Survey { run(seconds: number, to: Float64Array, cruise: number, wind: Float64Array): void; state(): Float64Array }
interface Quake { readonly step: number; load(top: number, bottom: number, grows: number, rise: number, from: number, speed: number, round?: boolean): void; run(steps: number): void; row(j: number): Float64Array; energy(): Float64Array }
interface Program {
  default(o: { module_or_path: Uint8Array }): Promise<unknown>;
  Works: new (dt: number) => Works;
  Truck: new (axles: Float64Array, fifth: number, bodies: Float64Array, engine: Float64Array) => Truck;
  Survey: { new (spec: Float64Array, x: number, y: number, z: number): Survey; tunnel(spec: Float64Array, rate: number, lean: number, wind: number): Float64Array };
  Quake: new (r: Float64Array, z: Float64Array, layers: Float64Array, fade: number) => Quake;
}
async function motion() {
  const m = (await import(join(folder, "motion.js"))) as Program;
  await m.default({ module_or_path: readFileSync(join(folder, "motion_bg.wasm")) });
  return m;
}
type Got = Partial<Record_>;

/* ---------- The wheel loader ---------- */
async function loader(): Promise<Got> {
  const { Works } = await motion();
  const DT = 0.0005;
  const got: Record<string, number> = {};
  {
    // The round that engine/dig.ts worked out and wrote down.
    const file = readFileSync(process.env.DIG ?? join(dist, "dig.bin"));
    const round = new Round(file.buffer.slice(file.byteOffset, file.byteOffset + file.byteLength) as ArrayBuffer);
    got["loader.bucket"] = round.head.space / L.bucket.value;
    got["loader.round"] = round.long;
    got["loader.face"] = round.head.rock;
  }
  /** A loader alone on the quarry floor, and what its driver sees and does. */
  const alone = (lift: number, curl: number) => {
    const w = new Works(DT);
    w.loader(numbers(0, 0, lift, curl));
    const look = () => seen(w.riding());
    const until = (h: () => Hands, so: () => boolean, most = 30) => {
      let t = 0;
      for (; t < most && !so(); t += 10 * DT) {
        w.hands(new Float64Array(h()));
        w.run(10);
      }
      return t;
    };
    return { look, until };
  };
  const up = alone(CARRY, racked(CARRY));
  got["loader.weight"] = up.look().axles.reduce((s, a) => s + a, 0) / 9.81;
  got["loader.raise"] = up.until(() => [0, 0, 1, 1, 0], () => up.look().lift > HIGH - 0.02);
  const hold = () => Math.min(1, Math.max(-1, (HIGH - up.look().lift) * 7));
  got["loader.dump"] = up.until(() => [0, 0, 1, hold(), -1], () => up.look().curl < TIPPED + 0.03);
  const down = alone(HIGH, 0);
  got["loader.lower"] = down.until(() => [0, 0, 1, -1, 0], () => down.look().lift < CARRY + 0.01);
  for (const [id, gear] of [["first", 1], ["second", 2], ["back", -2]] as const) {
    const w = alone(CARRY, racked(CARRY));
    w.until(() => [1, gear, 0, 0, 0], () => false, 12);
    got[`loader.${id}`] = Math.abs(w.look().speed);
  }
  return { got };
}

/* ---------- The road truck ---------- */
const LB = 0.45359237;
/**
 * The brake rule's own rig: a tractor loaded to its ratings over the kingpin, and a trailer with no brakes
 * and 4,500 lb on its axle, 258 in behind the kingpin.
 */
function rig() {
  const [steer, drive, tail] = [12000 * LB, 40000 * LB, 4500 * LB];
  const [first, second, long, tractor] = [5, 6.32, 258 * 0.0254, 5700];
  const list: AxleSpec[] = [
    { at: 0, kind: "steer", rating: 12000 }, { at: first, kind: "drive", rating: 20000 }, { at: second, kind: "drive", rating: 20000 },
    { at: 0, kind: "bare", rating: 18000 },
  ];
  const ballast = steer + drive + tail - axleMass("steer") - 2 * axleMass("drive") - axleMass("bare") - tractor;
  const onTail = tail - axleMass("bare");
  const mid = (first + second) / 2;
  // Moments about the drives put the fifth wheel where the steer axle gets its share.
  const fifth = mid - ((steer - axleMass("steer")) * mid - tractor * (mid - 0.95)) / (ballast - onTail);
  list[3]!.at = fifth + long;
  return { list, fifth, bodies: [tractor, 0.95, 1.1, 1.5, ballast, (onTail * long) / ballast, 1.7, 2.2] };
}
async function truck(): Promise<Got> {
  const { Truck } = await motion();
  const got: Record<string, number> = {};
  const { list, fifth, bodies } = rig();
  for (const [speed] of T.stops) {
    const t = new Truck(axles(list), fifth, new Float64Array(bodies), engine());
    const look = () => told(t.state(), list.length);
    t.roll(speed.value);
    const from = look().gone;
    for (let s = 0; s < 30 && look().speed > 0.02; s += 0.02) t.slam(0.02);
    got[`truck.stop${Math.round(speed.value / 0.44704)}`] = look().gone - from;
  }
  return { got };
}

/* ---------- The survey drone ---------- */
async function drone(): Promise<Got> {
  const { Survey } = await motion();
  const got: Record<string, number> = {};
  const still = new Float64Array(3);
  {
    // Told to go far away faster than it can.
    const d = new Survey(SPEC(), 0, 40, 0);
    const far = new Float64Array([0, 40, 1e5]);
    d.run(25, far, 40, still);
    const from = d.state()[2]!;
    d.run(5, far, 40, still);
    got["drone.top"] = (d.state()[2]! - from) / 5;
  }
  got["drone.still"] = Survey.tunnel(SPEC(), (5300 * Math.PI) / 30, 0, 0)[1]!;
  // Held in the tunnel as NASA's was.
  const run = (rpm: number, nose: number) => Survey.tunnel(SPEC(), (rpm * Math.PI) / 30, (nose * Math.PI) / 180, D.wind.value);
  for (const nose of [20, 40]) [got[`drone.pull${nose}`], got[`drone.lift${nose}`]] = [...run(5300, nose)] as [number, number];
  const off = D.speeds.flatMap((rpm, i) => D.noses.flatMap((nose, k) => (nose ? [run(rpm, nose)[1]! / (D.lifts[i]![k]! * 4.4482216)] : [])));
  got["drone.lifts"] = Math.exp(off.reduce((s, v) => s + Math.log(v), 0) / off.length);
  return { got };
}

/* ---------- The ground, against Weaver Quarry ---------- */
/** Even steps as far as `even`, then longer ones, each `grow` times the last, up to `most`. */
function spaced(first: number, even: number, grow: number, most: number, end: number) {
  const out = [0];
  for (let d = first; out.at(-1)! < end; ) {
    out.push(out.at(-1)! + d);
    if (out.at(-1)! > even) d = Math.min(d * grow, most);
  }
  return out;
}
async function ground(): Promise<Got> {
  const { Quake } = await motion();
  const [FT, deep, rows] = [0.3048, G.soil.value, 5];
  const r = spaced(0.75, 275, 1.05, 4, 330);
  const z = [...Array.from({ length: rows + 1 }, (_, j) => (deep * j) / rows), ...spaced(0.8, 14 - deep, 1.12, 5, 130 - deep).slice(1).map((v) => v + deep)];
  const sway = (2 * Math.PI * G.soilShear.value) / 4 / deep;
  const damp = G.soilDamping.value;
  const q = new Quake(
    new Float64Array(r),
    new Float64Array(z),
    new Float64Array([
      rows, G.soilDensity.value, G.soilPress.value, G.soilShear.value, damp / sway, damp * sway,
      z.length - 1 - rows, G.rockDensity.value, G.rockPress.value, G.rockPress.value / G.rockRatio.value, 0, G.rockLoss.value,
    ]),
    262,
  );
  // 200 lb in 21 ft of hole, set off by Primacord, which burns down it at 6,400 m/s.
  const grows = (G.push.value * 200 * LB) / (21 * FT);
  q.load(15 * FT, 36 * FT, grows, G.rise.value, 15 * FT, 6400);
  const LONG = 450;
  const trace = [0, 1].map(() => r.map(() => new Float64Array(LONG)));
  for (let time = 0, n = 0; n < LONG; ) {
    q.run(1);
    time += q.step;
    if (time < n * 1e-3) continue;
    const now = q.row(0);
    for (let i = 0; i < r.length; i++) for (const w of [0, 1] as const) trace[w]![i]![n] = now[2 * i + w]!;
    n++;
  }
  const one = (far: number, way: 0 | 1) => {
    const i = Math.max(0, r.findIndex((v) => v >= far) - 1);
    const u = (far - r[i]!) / (r[i + 1]! - r[i]!);
    const [a, b] = [trace[way]![i]!, trace[way]![i + 1]!];
    return a.map((v, t) => v * (1 - u) + b[t]! * u);
  };
  const weaver: Record_["weaver"] = [];
  for (const [id, round] of Object.entries(TESTS))
    for (const g of round.rows)
      for (const way of [0, 1] as const) {
        const far = place(round, g);
        weaver.push([Number(id), Math.round(far / FT), way, g[way ? 3 : 1], Number(behind(one, round, far, way).toPrecision(4))]);
      }
  const ratio = (of: typeof weaver) => Math.exp(of.reduce((s, v) => s + Math.log(v[4] / v[3]), 0) / of.length);
  const single = (v: (typeof weaver)[number]) => SINGLES.includes(v[0]);
  const rest = weaver.filter((v) => !single(v));
  return {
    weaver,
    got: { "ground.singles": ratio(weaver.filter(single)), "ground.outward": ratio(rest.filter((v) => !v[2])), "ground.upward": ratio(rest.filter((v) => v[2])) },
  };
}

/* ---------- The solver against exact answers, and the opening shot's house ---------- */
async function solver(): Promise<Got> {
  const { Quake } = await motion();
  const got: Record<string, number> = {};
  const even = (n: number) => Float64Array.from({ length: n + 1 }, (_, i) => i);
  const [density, press, shear] = [2650, G.rockPress.value, 2295];
  {
    // Nothing damped and nothing let out until the first wave reaches the bottom, 12.5 ms on.
    const q = new Quake(even(80), even(80), new Float64Array([80, density, press, shear, 0, 0]), 1e9);
    q.load(20, 24, 1e-4, 3e-4, 20, 6400);
    let [first, last] = [0, 0];
    for (let t = 0; t < 12.5e-3; t += q.step) {
      q.run(1);
      if (t < 5.5e-3) continue;
      last = q.energy().reduce((s, v) => s + v, 0);
      first ||= last;
    }
    got["solver.energy"] = last / first;
  }
  {
    // The last strong wave from a push near the surface: when its top passes 200 m and 350 m.
    const q = new Quake(even(420), even(140), new Float64Array([140, density, press, shear, 0, 0]), 1e9);
    q.load(1, 3, 1e-4, 3e-3, 2, 1e9, true);
    const tops = [200, 350].map((at) => ({ at, most: 0, when: 0 }));
    for (let t = q.step; t < 0.21; t += q.step) {
      q.run(1);
      const row = q.row(0);
      for (const p of tops) if (-row[2 * p.at + 1]! > p.most) [p.most, p.when] = [-row[2 * p.at + 1]!, t];
    }
    got["solver.surface"] = 150 / (tops[1]!.when - tops[0]!.when);
  }
  {
    const n = 20000;
    const x = lean(Float32Array.from({ length: n }, (_, t) => 0.01 * Math.sin((2 * Math.PI * H.sway.value * t) / 1000)));
    const most = x.slice(n - 2000).reduce((m, v) => Math.max(m, Math.abs(v)), 0);
    got["solver.house"] = most / (0.01 / (2 * Math.PI * H.sway.value));
  }
  const file = readFileSync(process.env.GROUND ?? join(dist, "ground.bin"));
  const shake = new Shake(file.buffer.slice(file.byteOffset, file.byteOffset + file.byteLength) as ArrayBuffer);
  shake.charge(60);
  got["ground.house"] = peak(felt(shake, OPEN.shot.distance, OPEN.shot.times).speed);
  return { got };
}

/* ---------- The jaw crusher ---------- */
/** Forty seconds of crushing through the chart's sieves, once with the chamber kept full and once fed as the plant feeds it. */
async function jaw(): Promise<Got> {
  await init({ module_or_path: readFileSync(join(folder, "motion_bg.wasm")) });
  const kin = family(KIN.seed, KIN.whole, SPLIT);
  const [full, fed] = [crushed(kin, true, 8, 40), crushed(kin, false, 20, 40)];
  return { jaw: full.sizes.map(([open, chart, here], i) => [open, chart, here, fed.sizes[i]![2]]), rate: full.rate };
}

const parts = { loader, truck, drone, ground, solver, jaw };
const only = process.argv[2] as keyof typeof parts | undefined;
if (only) console.log(JSON.stringify(await parts[only]()));
else {
  const from = performance.now();
  const all = await Promise.all(
    Object.keys(parts).map(async (part) => {
      const p = Bun.spawn([process.execPath, import.meta.path, part], { stdout: "pipe", stderr: "inherit" });
      const said = await new Response(p.stdout).text();
      if ((await p.exited) !== 0) throw Error(`${part} did not finish`);
      return JSON.parse(said) as Got;
    }),
  );
  const out: Record_ = { program: program(), got: Object.assign({}, ...all.map((a) => a.got)), weaver: all.find((a) => a.weaver)!.weaver!, jaw: all.find((a) => a.jaw)!.jaw!, rate: all.find((a) => a.rate)!.rate! };
  writeFileSync(join(process.env.OUT ?? dist, "twin.json"), JSON.stringify(out));
  console.log(`twin.json: ${Object.keys(out.got).length} figures and ${out.weaver.length} gage readings in ${((performance.now() - from) / 1000).toFixed(0)} s`);
}

