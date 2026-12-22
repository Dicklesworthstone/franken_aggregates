/**
 * One round of a wheel loader, stone by stone, worked out by the motion program (frankensim) and written
 * down for the page to play. It costs several seconds of processor time for each second of motion, so it
 * is done here once and not on a visitor's phone.
 *
 *   bun engine/dig.ts           pours the face, works the round, writes dist/dig.bin
 *   bun engine/dig.ts pile      only the face, kept in dist/face.json for later runs
 *
 * The rock is what was sieved from a real blast (see BLAST in src/measured.ts), from FINEST to LARGEST. The
 * smaller part of it is left out. The machine moves in one plane: here it drives up to the face, backs away
 * and drives up to the hopper on one line. The page bends that line round the turn a loader makes, by the
 * distance it has driven.
 */
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { BUCKET_WIDE, GUARD, LIP, LOW, numbers, Operator, plates, seen, SHELL, turnBy } from "../src/figures/_digger";
import { HOPPER, pieces, PIT, rocks } from "../src/figures/_face";
import { held as hinge, NUMBERS, SOME, SPAN, SPUN } from "../src/figures/_round";
import { BLAST_FACTS, LOADER_FACTS } from "../src/measured";
import { drawn, shapesOf, type Stone, survey } from "./survey";

const dist = join(import.meta.dir, "dist");
const folder = resolve(process.env.MOTION ?? dist);
const { default: init, Works } = await import(join(folder, "motion.js"));
await init({ module_or_path: readFileSync(join(folder, "motion_bg.wasm")) });
type World = InstanceType<typeof Works>;

const FACE = process.env.FACE ?? join(dist, "face.json");
const f64 = (...a: (number | readonly number[])[]) => new Float64Array(a.flat() as number[]);
/** Place of a wall: where, how it is turned (w, x, y, z), its middle's offset, bounce and grip. */
const place = (at: readonly number[], q: readonly number[] = [1, 0, 0, 0], grip = 0.5) => f64(at, q, [0, 0, 0], 0, grip);
const about = (axis: "x" | "z", a: number) => (axis === "x" ? [Math.cos(a / 2), Math.sin(a / 2), 0, 0] : [Math.cos(a / 2), 0, 0, Math.sin(a / 2)]);
const cpu = () => process.cpuUsage().user / 1e6;
const DENSITY = BLAST_FACTS.density.value;
const [DROP, STEP] = [0.001, Number(process.env.STEP ?? 0.0005)];
/** Numbers for each stone from `Works.stones`: id, shape, size, place, turn (x, y, z, w), at rest. */
const ROW = 11;

let seed = 41;
const lot = () => ((seed = (seed * 16807) % 2147483647) / 2147483647);

const kin = rocks();
/** For each shape, the turn from its principal axes to the ones it is drawn in. */
let own: Stone["turn"][] = [];
function ground(dt: number): World {
  const w = new Works(dt);
  own = kin.corners.map((c, i) => [...w.shape(new Float64Array(c), new Uint32Array(kin.rings[i]!), 8)] as unknown as Stone["turn"]);
  w.wall(0, 0, f64(40, 1, 14), place([0, -1, 0], undefined, 0.65), false);
  return w;
}
/** The face stands against the bench. One side runs on into the muckpile; the other is open once it is poured. */
function pit(dt: number, open = false) {
  const w = ground(dt);
  for (const k of open ? [-1] : [-1, 1]) w.wall(0, 0, f64(7, 6, 0.5), place([PIT.back - 5, 6, k * (PIT.half + 0.5)]), false);
  w.wall(0, 0, f64(0.5, 6, 12), place([PIT.back + 0.5, 6, 5], undefined, 0.6), false);
  return w;
}
/** A steel hopper over a feeder that carries the rock away to one side. */
function mouth(dt: number, x: number) {
  const w = ground(dt);
  const H = HOPPER;
  const rise = H.rim - H.floor;
  const T = 0.05;
  for (const s of [-1, 1]) {
    // Two sloping sides along the machine's way, then the two ends.
    const run = (H.long - H.neck) / 2;
    const long = Math.hypot(run, rise);
    const a = Math.atan2(run, rise);
    w.wall(0, 0, f64(T, long / 2, H.wide / 2), place([x + s * (H.neck / 2 + run / 2 + T * Math.cos(a)), H.floor + rise / 2 - T * Math.sin(a), 0], about("z", -s * a), 0.4), false);
    w.wall(0, 0, f64(H.long / 2, s > 0 ? rise / 2 - H.gate / 2 : rise / 2, T), place([x, s > 0 ? H.floor + H.gate + (rise - H.gate) / 2 : H.floor + rise / 2, s * (H.wide / 2 + T)], undefined, 0.4), false);
  }
  const pan = w.wall(0, 0, f64(H.neck / 2, 0.1, H.wide / 2 + 2), place([x, H.floor - 0.1, 1], undefined, 0.6), false);
  w.drift(pan, 0, 0, H.speed, 0);
  w.sink(f64([x - 3, -1, H.wide / 2 + 1.6]), f64([x + 3, H.floor + 3, H.wide / 2 + 8]));
  return w;
}

/* ---------- The face ---------- */
interface Pile { foot: number; stones: number[] }
/** Stones as they are drawn. */
const lying = (s: ArrayLike<number>, i: number): Stone => ({ shape: s[i + 1]!, size: s[i + 2]!, at: [s[i + 3]!, s[i + 4]!, s[i + 5]!], turn: drawn([s[i + 9]!, s[i + 6]!, s[i + 7]!, s[i + 8]!], own[s[i + 1]!]!) });
/** The lane that is dug, from the foot of the rock to the bench behind it. */
function lane({ foot, stones }: Pile) {
  const all = Array.from({ length: stones.length / ROW }, (_, i) => lying(stones, i * ROW));
  return survey(kin, all, [foot, PIT.back - 0.1, -BUCKET_WIDE / 2, BUCKET_WIDE / 2], () => 0);
}
function heap(): Pile {
  const w = pit(DROP);
  const { back, half, high } = PIT;
  // As much as a face of that height holds at the slope loose rock lies at, with a level crest behind.
  const room = ((high * high) / Math.tan((38 * Math.PI) / 180) / 2 + 1.2 * high) * 2 * half;
  const sizes = pieces(room * 1550, lot);
  let kg = 0;
  for (let i = 0; i < sizes.length; ) {
    // A few at a time, well apart, over the crest.
    for (let k = 0; k < 10 && i < sizes.length; k++, i++) {
      const q = [lot() - 0.5, lot() - 0.5, lot() - 0.5, lot() - 0.5];
      const n = Math.hypot(...q);
      const z = -half + ((k % 5) + 0.5 + (lot() - 0.5) * 0.3) * 0.4 * half;
      w.stone(Math.floor(lot() * kin.solids.length), sizes[i]!, f64([back - 0.45 - Math.floor(k / 5) * 0.9 - lot() * 0.2, high + 0.8 + sizes[i]! * 0.6, z], q.map((v) => v / n), [-0.4, -2.5, 0], [0, 0, 0]));
      kg += DENSITY * sizes[i]! ** 3;
    }
    w.run(Math.round(0.25 / DROP));
    if (i % 200 === 0) console.log(`${i} of ${sizes.length} stones down, ${cpu().toFixed(0)} s of processor time`);
  }
  w.run(Math.round(2 / DROP));
  // With one side taken away, the rock runs out there to the slope it lies at by itself.
  const poured = w.stones() as Float32Array;
  const open = pit(DROP, true);
  for (let i = 0; i < poured.length; i += ROW) put(open, poured, i);
  open.restless(true);
  for (let k = 1; k <= 5; k++) {
    open.run(Math.round(1 / DROP));
    console.log(`${k} s with its side open, ${cpu().toFixed(0)} s of processor time`);
  }
  const stones = Array.from(open.stones() as Float32Array);
  // Tops of the stones by quarter metre say where the foot is and how steep it lies.
  const tops = new Map<number, number>();
  for (let i = 0; i < stones.length; i += ROW) {
    const at = Math.floor(stones[i + 3]! * 4) / 4;
    if (Math.abs(stones[i + 5]!) < BUCKET_WIDE / 2) tops.set(at, Math.max(tops.get(at) ?? 0, stones[i + 4]! + stones[i + 2]! * 0.45));
  }
  const line = [...tops].sort((a, b) => a[0] - b[0]);
  const foot = line.find(([, y]) => y > 0.45)![0];
  const up = line.filter(([x, y]) => x >= foot + 0.25 && y < high * 0.85);
  const slope = (Math.atan2(up.at(-1)![1] - up[0]![1], up.at(-1)![0] - up[0]![0]) * 180) / Math.PI;
  const pile = { foot, stones };
  const { space, rock } = lane(pile);
  console.log(`face: ${sizes.length} stones, ${(kg / 1000).toFixed(0)} t, foot at ${foot.toFixed(2)}, about ${slope.toFixed(0)}°, ${((100 * rock) / space).toFixed(0)}% rock and the rest hollows, ${cpu().toFixed(0)} s of processor time`);
  console.log(line.map(([x, y]) => `${x}:${y.toFixed(1)}`).join(" "));
  return pile;
}
if (process.argv[2] === "pile" || !existsSync(FACE)) writeFileSync(FACE, JSON.stringify(heap()));
if (process.argv[2] === "pile") process.exit();
const pile = JSON.parse(readFileSync(FACE, "utf8")) as Pile;

/* ---------- The round ---------- */
/** Inside the bucket, by its own section: from the hinge, turned with its floor. */
const SECTION = [...SHELL, GUARD[1], [1.5, 0.75], [1.6, -0.2]] as const;
function aboard(x: number, y: number) {
  let odd = false;
  for (let i = 0, j = SECTION.length - 1; i < SECTION.length; j = i++) {
    const [[x1, y1], [x2, y2]] = [SECTION[i]!, SECTION[j]!];
    if (y1 > y !== y2 > y && x < ((x2 - x1) * (y - y1)) / (y2 - y1) + x1) odd = !odd;
  }
  return odd;
}
type Seen = ReturnType<typeof seen>;
/** Where the bucket's hinge is along the machine's way, and how its floor lies. */
const held = (s: Seen) => {
  const h = hinge(s);
  return { ...h, x: s.x + h.x };
};
const inside = (stones: ArrayLike<number>, i: number, b: ReturnType<typeof held>) => {
  const [x, y] = turnBy([stones[i + 3]! - b.x, stones[i + 4]! - b.y], -b.a);
  return Math.abs(stones[i + 5]!) < BUCKET_WIDE / 2 && aboard(x, y);
};
const turn = pile.foot - LIP - PIT.away;
const round = { pile: pile.foot, turn, side: turn + HOPPER.away };
const EACH = 1 / 30;

interface Kept { riding: number[]; stones: Float32Array; bucket: ReturnType<typeof held> }
const kept: Kept[] = [];
const jobs: [string, number][] = [];
function put(w: World, s: ArrayLike<number>, i: number, move = (x: number, y: number) => [x, y, 0] as readonly number[]) {
  const [x, y, a] = move(s[i + 3]!, s[i + 4]!) as [number, number, number];
  const [qx, qy, qz, qw] = [s[i + 6]!, s[i + 7]!, s[i + 8]!, s[i + 9]!];
  const [c, d] = [Math.cos(a / 2), Math.sin(a / 2)];
  return w.stone(s[i + 1]!, s[i + 2]!, f64([x, y, s[i + 5]!], [c * qw - d * qz, c * qx - d * qy, c * qy + d * qx, c * qz + d * qw], [0, 0, 0], [0, 0, 0])) as number;
}
function drive(w: World, lift: number, curl: number) {
  const frame = w.loader(numbers(turn, 0, lift, curl));
  for (const p of plates()) w.wall(frame, 0, f64(p.half), place(p.at, about("z", p.tilt), 0.4), false);
}
const op = new Operator(round);
let time = 0;
let most = 0;
/** Works until the operator takes up `until`. */
function work(w: World, until: string) {
  let last = "";
  for (let k = 0; ; k++) {
    const s = seen(w.riding());
    const stones = w.stones() as Float32Array;
    const bucket = held(s);
    let [n, kg] = [0, 0];
    for (let i = 0; i < stones.length; i += ROW) if (inside(stones, i, bucket)) [n, kg] = [n + 1, kg + DENSITY * stones[i + 2]! ** 3];
    if (op.job !== last) {
      jobs.push([op.job, kept.length]);
      // What is still aboard once the machine has backed off.
      if (op.job === "over") most = kg;
      console.log(`${time.toFixed(1).padStart(5)} s  ${op.job.padEnd(5)} at ${(s.x - turn).toFixed(2)} m, ${s.speed.toFixed(2)} m/s, arms ${((s.lift * 180) / Math.PI).toFixed(0)}°, floor ${((s.curl * 180) / Math.PI).toFixed(0)}°, axles ${s.axles.map((a) => (a / 9810).toFixed(1)).join(" and ")} t, ${n} stones and ${kg.toFixed(0)} kg aboard, ${cpu().toFixed(0)} s of processor`);
      last = op.job;
    }
    kept.push({ riding: [...(w.riding() as Float64Array), kg], stones, bucket });
    if (op.job === until || op.job === "done" || time > 90) return { s, stones, bucket };
    w.hands(f64(op.look(s, EACH)));
    // Stones may be left to rest, except while the bucket is among them.
    w.restless(s.x + LIP > pile.foot - 0.6 || op.job === "tip");
    w.run(Math.round(EACH / STEP));
    time += EACH;
  }
}
const first = pit(STEP, true);
for (let i = 0; i < pile.stones.length; i += ROW) put(first, pile.stones, i);
drive(first, LOW, 0);
const face = lane(pile);
const dug = work(first, "over");
/** What the load takes up in the bucket, over the shell it lies in. */
const load = (() => {
  const { x, y, a } = dug.bucket;
  const shell = [...SHELL, GUARD[1]].map(([u, v]) => {
    const [p, q] = turnBy([u, v], a);
    return [x + p, y + q] as const;
  });
  const aboard: Stone[] = [];
  for (let i = 0; i < dug.stones.length; i += ROW) if (inside(dug.stones, i, dug.bucket)) aboard.push(lying(dug.stones, i));
  const floor = (at: number) => {
    let low: number | undefined;
    for (let i = 0; i + 1 < shell.length; i++) {
      const [[x1, y1], [x2, y2]] = [shell[i]!, shell[i + 1]!];
      if (x1 > at !== x2 > at) low = Math.min(low ?? Infinity, y1 + ((at - x1) / (x2 - x1)) * (y2 - y1));
    }
    return low;
  };
  const xs = shell.map(([at]) => at);
  return survey(kin, aboard, [Math.min(...xs), Math.max(...xs), -BUCKET_WIDE / 2, BUCKET_WIDE / 2], floor);
})();

// At the turn the machine stands still. It is set down in front of the hopper as it was, with its load.
const second = mouth(STEP, round.side + HOPPER.ahead);
drive(second, dug.s.lift, dug.s.curl);
const now = held(seen(second.riding()));
const across: number[] = [];
for (let i = 0; i < dug.stones.length; i += ROW) {
  if (!inside(dug.stones, i, dug.bucket)) continue;
  put(second, dug.stones, i, (x, y) => {
    const [u, v] = turnBy([x - dug.bucket.x, y - dug.bucket.y], now.a - dug.bucket.a);
    return [now.x + u, now.y + v, now.a - dug.bucket.a];
  });
  across.push(dug.stones[i]!);
}
const change = kept.length;
work(second, "home");
console.log(`round of ${time.toFixed(1)} s, ${(most / 1000).toFixed(2)} t in the bucket, which takes up ${load.space.toFixed(2)} m³ of the rated ${LOADER_FACTS.bucket.value}, or ${((100 * load.space) / LOADER_FACTS.bucket.value).toFixed(0)}%, and is ${((100 * load.rock) / load.space).toFixed(0)}% rock; the face is ${((100 * face.rock) / face.space).toFixed(1)}% rock, with ${((100 * face.twice) / face.space).toFixed(1)}% in two stones at once; ${cpu().toFixed(0)} s of processor time`);

/* ---------- Writing it down ---------- */
/** A stone's place at a look. In the bucket it is written from the bucket, where it lies still. */
function pose(s: ArrayLike<number>, i: number, b?: ReturnType<typeof held>): Key["p"] {
  let [x, y] = [s[i + 3]!, s[i + 4]!];
  const [w, ...v] = lying(s, i).turn;
  let q = [...v, w];
  if (b) {
    [x, y] = turnBy([x - b.x, y - b.y], -b.a);
    const [c, d] = [Math.cos(-b.a / 2), Math.sin(-b.a / 2)];
    q = [c * q[0]! - d * q[1]!, c * q[1]! + d * q[0]!, c * q[2]! + d * q[3]!, c * q[3]! - d * q[2]!];
  }
  // The last part of a turn is left out of the file, so it is made positive.
  const sign = q[3]! < 0 ? -1 : 1;
  return [x, y, s[i + 5]!, sign * q[0]!, sign * q[1]!, sign * q[2]!, sign * q[3]!];
}
const GONE: Key["p"] = [0, -50, 0, 0, 0, 0, 1];
const shapes = new Map<number, [number, number]>();
/** Where every stone was at every second look, and on both sides of the change from the face to the hopper. */
const paths = new Map<number, Key[]>();
for (let k = 0; k < kept.length; k++) {
  if (k % SOME && k !== change && k !== change - 1 && k !== kept.length - 1) continue;
  const { stones, bucket } = kept[k]!;
  const here = new Set<number>();
  for (let i = 0; i < stones.length; i += ROW) {
    // A stone of the second world is named by what it was in the first.
    const id = k < change ? stones[i]! : across[stones[i]!]!;
    here.add(id);
    if (k < change && !shapes.has(id)) shapes.set(id, [stones[i + 1]!, stones[i + 2]!]);
    const rides = inside(stones, i, bucket);
    if (!paths.has(id)) paths.set(id, []);
    paths.get(id)!.push({ k, rides, p: pose(stones, i, rides ? bucket : undefined) });
  }
  // Gone down the feeder.
  if (k >= change) for (const id of across) if (!here.has(id) && paths.get(id)!.at(-1)!.p !== GONE) paths.get(id)!.push({ k, rides: false, p: GONE });
}
/** Farthest that a stone may be drawn from where it was, m, and in the parts of its turn. */
const [NEAR, LIKE] = [0.015, 0.03];
/** The fewest of a stone's places between which it goes straight. */
function bends(path: Key[]): Key[] {
  const keep = new Set([0, path.length - 1]);
  const split = (from: number, to: number) => {
    const [a, b] = [path[from]!, path[to]!];
    let [worst, at] = [1, 0];
    for (let i = from + 1; i < to; i++) {
      const t = (path[i]!.k - a.k) / (b.k - a.k);
      const off = path[i]!.p.map((v, n) => v - (a.p[n]! + (b.p[n]! - a.p[n]!) * t));
      const far = Math.max(Math.hypot(off[0]!, off[1]!, off[2]!) / NEAR, Math.hypot(...off.slice(3)) / LIKE);
      if (far > worst) [worst, at] = [far, i];
    }
    if (at) keep.add(at), split(from, at), split(at, to);
  };
  // Getting into the bucket or out of it, crossing to the hopper and going down the feeder are never smoothed over.
  let from = 0;
  for (let i = 1; i <= path.length; i++) {
    const [a, b] = [path[i - 1]!, path[i]];
    if (b && a.rides === b.rides && a.k < change === b.k < change && b.p !== GONE) continue;
    keep.add(from).add(i - 1);
    split(from, i - 1);
    from = i;
  }
  return [...keep].sort((a, b) => a - b).map((i) => path[i]!);
}
const numbers16: number[] = [];
const i16 = (v: number) => numbers16.push(Math.max(-32767, Math.min(32767, Math.round(v))));
let written = 0;
const ids = [...shapes.keys()].sort((a, b) => a - b);
if (ids.some((id, i) => id !== i)) throw Error("the stones are not numbered from 0");
for (const id of ids) {
  const path = bends(paths.get(id)!);
  i16(path.length);
  for (const { k, rides, p } of path) {
    i16(k * 2 + (rides ? 1 : 0));
    p.slice(0, 3).forEach((v) => i16(v * SPAN));
    p.slice(3, 6).forEach((v) => i16(v * SPUN));
  }
  written += path.length;
}
const riding = new Float32Array(kept.flatMap((k) => k.riding));
if (riding.length !== kept.length * NUMBERS) throw Error("the machine has other numbers than the reader expects");
const head = new TextEncoder().encode(
  JSON.stringify({ each: EACH, frames: kept.length, change, jobs, turn, foot: pile.foot, hopper: round.side + HOPPER.ahead, rock: Number((face.rock / face.space).toFixed(4)), load: Math.round(most), space: Number(load.space.toFixed(3)), cost: Math.round(cpu()), shapes: shapesOf(kin), stones: ids.map((id) => [shapes.get(id)![0], Math.round(shapes.get(id)![1] * 1000)]) }),
);
const out = new Uint8Array(4 + head.length + ((4 - (head.length % 4)) % 4) + riding.byteLength + 2 * numbers16.length);
new DataView(out.buffer).setUint32(0, head.length, true);
out.set(head, 4);
let at = 4 + head.length + ((4 - (head.length % 4)) % 4);
out.set(new Uint8Array(riding.buffer), at);
at += riding.byteLength;
out.set(new Uint8Array(Int16Array.from(numbers16).buffer), at);
const file = process.env.OUT ?? join(dist, "dig.bin");
writeFileSync(file, out);
console.log(`${file}: ${kept.length} looks, ${written} places of stones, ${(out.length / 1024).toFixed(0)} KB`);
