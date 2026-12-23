/**
 * A Caterpillar 980, thirty tonnes, that steers by bending in the middle. Metres: x forward from the front
 * axle, y up, z to the driver's right. Its pins, bucket, tires and heights are those of `_digger.ts` and the
 * specification it reads, so the drawing and the machine that frankensim moves are one. Lift arms hang on a
 * tower, a bellcrank on the arms, a cylinder behind the crank and a link in front of it; every pin stays
 * where the lengths of the parts allow.
 */
import * as THREE from "three";
import { LOADER_FACTS as F } from "../measured";
import { BUCKET_WIDE, CARRY, cylinders, EDGE, far, GUARD, HIGH, linkage, LOW, type P2, PINS as PIN, plus, racked, SHELL, TIPPED, turnBy } from "./_digger";
import { breathe } from "./lib";
import { heapOn } from "./_load";
import { clad, type Bakery } from "./_matter";
import { bar, beam, bolts, Kit, plate, ring, slab, turned, type G } from "./_parts";
import { loft, tube, type RigFinishes } from "./_rig";
import { REPOSE } from "./_ground";

type Finish = keyof RigFinishes | "worn";
const PI = Math.PI;
/** Tyres 29.5R25: radius off the ground, height of the axle, width and half the track; and the distance between the axles. */
export const LOADER = { tyre: F.free.value, axle: F.axle.value, wide: 0.75, track: F.tread.value / 2, base: F.base.value };
const { tyre: R, wide: W, track: T, base: BASE } = LOADER;

/** The least the bucket can be tipped with the arms at `lift`: its stops meet the arms. */
export const stop = (lift: number) => -0.18 - Math.min(1, Math.max(0, lift / 0.78)) * 0.62;
export interface Loading {
  /** Distance driven, m, and the bend between the frames, radians. */
  gone: number;
  bend: number;
  /** Rise of the frames on their tyres, m, and how far the nose is up, radians. */
  rise?: number;
  pitch?: number;
  lift: number;
  curl: number;
  /** How full the bucket is, from 0 to 1. */
  full: number;
}
export async function loader(f: RigFinishes, bake: Bakery, stone = "#a9a294") {
  const fin: Record<Finish, THREE.Material> = { ...f, worn: clad(bake.get("worn", 512), { color: "#b9b2a8", metalness: 0.7, tiles: 0.9, fixed: false, dust: 0.25 }) };
  const group = new THREE.Group();
  const body = new THREE.Group();
  group.add(body);
  const [front, rear] = [new THREE.Group(), new THREE.Group()];
  // The front frame carries its own axle; the rear frame hangs on the hitch halfway between the two.
  rear.position.x = -BASE / 2;
  body.add(front, rear);

  /* ---------- Wheels ---------- */
  const spun: THREE.Object3D[] = [];
  const wheel = new Kit<Finish>();
  const half = W / 2;
  const profile: P2[] = [[0.33, -half + 0.07], [0.44, -half], [0.7, -half - 0.015], [R - 0.12, -half + 0.03], [R - 0.045, -half + 0.12], [R - 0.045, half - 0.12], [R - 0.12, half - 0.03], [0.7, half + 0.015], [0.44, half], [0.33, half - 0.07]];
  wheel.add("rubber", turned(profile, 56));
  // Rock tread: bars that lean out from the middle, each side half a pitch behind the other.
  for (let i = 0; i < 22; i++) {
    for (const s of [-1, 1]) {
      const g = slab(0.15, 0.075, half + 0.02, 0, 0, 0, 0.012).rotateY(s * 0.42).translate(0, R - 0.028, (s * half) / 2);
      wheel.add("rubber", g.rotateZ(((i + (s > 0 ? 0.5 : 0)) / 22) * PI * 2));
    }
  }
  wheel.add("paint", turned([[0.05, 0.1], [0.2, 0.1], [0.24, 0.13], [0.27, 0.02], [0.32, 0.02], [0.33, 0.3], [0.36, 0.33], [0.36, -0.33], [0.33, -0.3], [0.31, -0.04], [0.05, -0.02]], 44));
  wheel.add("paint", turned([[0.0, 0.2], [0.13, 0.2], [0.16, 0.16], [0.16, 0.08], [0, 0.08]], 30));
  wheel.add("chrome", ...bolts(0.026, ring(0.215, 16), 0.125));
  const tyre = wheel.build(fin);
  for (const [axle, home] of [[0, front], [-BASE / 2, rear]] as const) {
    for (const s of [-1, 1]) {
      const w = new THREE.Group();
      w.position.set(axle, LOADER.axle, s * T);
      const inner = tyre.clone();
      inner.rotation.y = s > 0 ? 0 : PI;
      w.add(inner);
      w.userData.side = s;
      home.add(w);
      spun.push(w);
    }
  }

  await breathe();
  /* ---------- Front frame: axle, tower and the hitch ---------- */
  const y0 = LOADER.axle;
  const nose = new Kit<Finish>();
  nose.add("frame", turned([[0.1, -T + 0.2], [0.19, -T + 0.22], [0.2, -0.42], [0.31, -0.24], [0.33, 0.24], [0.2, 0.42], [0.19, T - 0.22], [0.1, T - 0.2]], 32).translate(0, y0, 0));
  const tower: P2[] = [[-1.42, 0.78], [-0.1, 0.72], [0.34, 1.0], [0.3, 1.28], [-0.16, 1.72], [-0.24, 2.4], [-0.4, 2.56], [-0.86, 2.62], [-1.06, 2.5], [-1.2, 1.7], [-1.42, 1.46]];
  for (const z of [-0.4, 0.4]) nose.add("paint", plate(tower, 0.05, z, [[PIN.tower[0], PIN.tower[1], 0.09], [PIN.tilt[0], PIN.tilt[1], 0.075]], 0.008));
  const [lx, ly] = PIN.lift;
  for (const z of [-0.56, 0.56]) nose.add("paint", plate([[lx - 0.24, ly - 0.36], [lx + 0.3, ly - 0.36], [lx + 0.16, ly + 0.14], [lx - 0.14, ly + 0.14]], 0.05, z, [[lx, ly, 0.06]], 0.008));
  nose.add("paint", slab(1.2, 0.05, 0.84, -0.8, 1.44, 0), slab(0.05, 0.62, 0.8, 0.3, 1.1, 0), slab(0.06, 0.6, 0.8, -1.12, 1.8, 0), slab(1.7, 0.06, 0.84, -0.55, 0.76, 0));
  nose.add("chrome", bar(0.075, 1.36, PIN.tower[0], PIN.tower[1], 0, 24), bar(0.07, 0.92, PIN.tilt[0], PIN.tilt[1], 0, 24), bar(0.055, 1.5, lx, ly, 0, 24));
  // Fenders over the front tyres, on brackets, with the lamps above.
  for (const s of [-1, 1]) {
    const arc: P2[] = [];
    for (let i = 0; i <= 14; i++) arc.push([Math.cos(0.5 + (i / 14) * 1.9) * (R + 0.13), y0 + Math.sin(0.5 + (i / 14) * 1.9) * (R + 0.13)]);
    const back = arc.map(([x, y]) => [x * 0.965, y0 + (y - y0) * 0.965] as const).reverse();
    nose.add("black", plate([...arc, ...back], W + 0.04, s * T, [], 0.01));
    nose.add("paint", beam([-0.72, 1.9, s * 0.45], [-0.6, 1.92, s * (T - 0.3)], 0.1, "box"), beam([-0.62, 1.88, s * 1.0], [-0.62, 2.62, s * 1.0], 0.07, "box"));
    nose.add("black", slab(0.16, 0.2, 0.34, -0.6, 2.66, s * 1.02, 0.03));
    nose.add("lamp", slab(0.02, 0.14, 0.13, -0.51, 2.66, s * 1.1, 0.008));
    nose.add("amber", slab(0.02, 0.14, 0.1, -0.51, 2.66, s * 0.94, 0.008));
  }
  // Hitch plates and pins, and the steering cylinders' eyes.
  for (const y of [0.78, 1.4]) nose.add("frame", slab(0.62, 0.06, 0.5, -BASE / 2 + 0.2, y, 0));
  nose.add("chrome", bar(0.07, 0.86, 0, 0, 0, 24).rotateX(PI / 2).translate(-BASE / 2, 1.09, 0));
  front.add(nose.build(fin));

  await breathe();
  /* ---------- Rear frame: engine, cab, tanks ---------- */
  const tail = new Kit<Finish>();
  tail.add("frame", turned([[0.1, -T + 0.2], [0.19, -T + 0.22], [0.2, -0.42], [0.31, -0.24], [0.33, 0.24], [0.2, 0.42], [0.19, T - 0.22], [0.1, T - 0.2]], 32).translate(-BASE / 2, y0, 0));
  const END = -(BASE / 2 + F.tail.value);
  for (const z of [-0.44, 0.44]) tail.add("paint", plate([[0.32, 0.86], [0.32, 1.34], [-0.4, 1.6], [-4.3, 1.6], [-4.3, 1.1], [-2.6, 0.82]], 0.05, z, [], 0.008));
  for (const y of [0.9, 1.28]) tail.add("frame", slab(0.6, 0.07, 0.9, 0.02, y, 0));
  tail.add("frame", slab(1.7, 0.06, 0.7, -0.6, F.under.value + 0.2, 0));
  tail.add("paint", slab(4.1, 0.05, 0.9, -2.2, 1.6, 0));
  // Hood: rises to the cab and rounds off over the counterweight.
  const hood = F.hood.value;
  tail.add("paint", loft([[-4.3, 1.7, hood - 0.56, 0.66, 0.54, 0.18], [-4.25, 1.6, hood - 0.44, 0.74, 0.62, 0.2], [-3.9, 1.58, hood - 0.3, 0.79, 0.68, 0.18], [-2.7, 1.58, hood - 0.11, 0.82, 0.71, 0.15], [-1.34, 1.58, hood, 0.82, 0.71, 0.13], [-1.32, 1.58, hood - 0.02, 0.8, 0.69, 0.13]]));
  for (const s of [-1, 1]) {
    for (let i = 0; i < 9; i++) tail.add("black", slab(0.07, 0.62, 0.02, -2.0 - i * 0.125, 2.24, s * 0.79, 0.004));
    tail.add("black", slab(0.02, 0.5, 0.01, -1.62, 2.24, s * 0.795, 0.003), slab(0.7, 0.02, 0.02, -3.5, 2.14, s * 0.77, 0.004));
    // Rear fenders, steps and the platforms beside the cab.
    const arc: P2[] = [];
    for (let i = 0; i <= 14; i++) arc.push([-BASE / 2 + Math.cos(0.75 + (i / 14) * 1.75) * (R + 0.14), y0 + Math.sin(0.75 + (i / 14) * 1.75) * (R + 0.14)]);
    tail.add("black", plate([...arc, ...arc.map(([x, y]) => [-BASE / 2 + (x + BASE / 2) * 0.965, y0 + (y - y0) * 0.965] as const).reverse()], W + 0.02, s * T, [], 0.01));
    tail.add("paint", slab(1.45, 0.06, 0.62, -0.3, 1.95, s * 0.98));
    tail.add("paint", slab(0.62, 0.72, 0.42, -0.42, 1.52, s * 0.86, 0.04));
    for (let i = 0; i < 5; i++) tail.add("frame", slab(0.34, 0.035, 0.24, 0.12 - i * 0.04, 0.5 + i * 0.3, s * (1.24 - i * 0.025)));
    for (const x of [-0.06, 0.3]) tail.add("frame", beam([x - 0.02, F.under.value, s * 1.24], [x - 0.16, 1.93, s * 1.16], 0.05, "box"));
    tail.add("black", tube([[0.38, 1.98, s * 1.27], [0.37, 2.98, s * 1.22], [0.22, 3.08, s * 1.2]], 0.018), tube([[-0.98, 1.98, s * 1.27], [-0.98, 2.85, s * 1.27], [-0.4, 2.85, s * 1.27], [-0.4, 1.98, s * 1.27]], 0.018));
    tail.add("lamp", slab(0.02, 0.12, 0.16, -4.31, 2.36, s * 0.36, 0.006));
    tail.add("red", slab(0.02, 0.1, 0.2, END - 0.01, 1.46, s * 0.95, 0.006));
  }
  // Radiator grille, counterweight, stack and air intake.
  for (let i = 0; i < 9; i++) tail.add("black", slab(0.02, 0.03, 0.96, -4.305, 1.8 + i * 0.055, 0, 0.004));
  const weight: P2[] = [[-4.0, 0.95], [-4.0, 1.62], [END, 1.62], [END, 1.2], [END + 0.2, 0.95]];
  tail.add("paint", plate(weight, 2.6, 0, [], 0.04));
  const pipe = F.exhaust.value;
  tail.add("chrome", tube([[-2.1, 2.8, 0.3], [-2.1, pipe - 0.16, 0.3], [-2.2, pipe, 0.3]], 0.06, 16));
  tail.add("black", turned([[0.02, -0.17], [0.13, -0.17], [0.13, 0.12], [0.17, 0.13], [0.17, 0.17], [0.02, 0.2]], 28).rotateX(-PI / 2).translate(-1.75, hood + 0.17, -0.32), bar(0.095, 0.42, 0, 0, 0, 20).rotateX(PI / 2).translate(-2.1, hood + 0.14, 0.3));
  await breathe();
  // Cab: four posts, a floor, a roof that overhangs, and glass between.
  const cab = { x0: -1.2, x1: 0.28, low: 1.96, sill: 2.4, high: F.cab.value - 0.19, w: 0.78 };
  const [glass, tallest] = [(cab.sill + cab.high) / 2, cab.high - cab.sill];
  tail.add("paint", slab(cab.x1 - cab.x0, 0.46, cab.w * 2, (cab.x0 + cab.x1) / 2, cab.low + 0.21, 0, 0.03));
  for (const s of [-1, 1]) {
    tail.add("black", beam([cab.x1 + 0.02, cab.sill - 0.02, s * cab.w], [cab.x1 - 0.12, cab.high, s * (cab.w - 0.05)], 0.09, "box"), beam([cab.x0, cab.sill - 0.02, s * cab.w], [cab.x0 + 0.04, cab.high, s * (cab.w - 0.05)], 0.1, "box"), beam([-0.62, cab.sill, s * cab.w], [-0.62, cab.high, s * (cab.w - 0.05)], 0.05, "box"));
    tail.add("glass", slab(0.76, tallest - 0.06, 0.012, -0.2, glass, s * (cab.w - 0.03), 0.003), slab(0.52, tallest - 0.06, 0.012, -0.9, glass, s * (cab.w - 0.03), 0.003));
    tail.add("black", tube([[cab.x1 - 0.08, cab.high - 0.08, s * 0.74], [cab.x1 + 0.2, cab.high - 0.12, s * 1.07]], 0.016), slab(0.05, 0.36, 0.2, cab.x1 + 0.22, cab.high - 0.36, s * 1.12, 0.02));
  }
  tail.add("glass", slab(0.012, tallest, cab.w * 2 - 0.1, 0, 0, 0, 0.003).rotateZ(0.105).translate(cab.x1 - 0.04, glass + 0.02, 0), slab(0.012, tallest - 0.1, cab.w * 2 - 0.1, cab.x0 + 0.02, glass, 0, 0.003));
  const top = cab.high;
  tail.add("paint", loft([[cab.x0 - 0.16, top, top + 0.13, 0.8, 0.72, 0.05], [cab.x0 - 0.1, top - 0.02, top + 0.19, 0.84, 0.76, 0.06], [cab.x1 + 0.06, top - 0.02, top + 0.19, 0.84, 0.76, 0.06], [cab.x1 + 0.22, top + 0.01, top + 0.13, 0.8, 0.72, 0.05]]));
  tail.add("lamp", ...[-0.54, -0.28, 0.28, 0.54].map((z) => slab(0.05, 0.09, 0.15, cab.x1 + 0.23, top + 0.07, z, 0.01)));
  tail.add("amber", turned([[0, -0.05], [0.055, -0.05], [0.05, 0.05], [0, 0.07]], 20).rotateX(-PI / 2).translate(-1.05, top + 0.24, 0.4));
  // Seat, column and a driver-side console, seen through the glass.
  tail.add("black", slab(0.46, 0.14, 0.5, -0.66, 2.54, 0, 0.05), slab(0.14, 0.72, 0.48, -0.92, 2.9, 0, 0.05), slab(0.1, 0.5, 0.1, -0.1, 2.6, 0, 0.03), slab(0.5, 0.1, 0.12, -0.6, 2.76, 0.34, 0.03));
  tail.add("black", new THREE.TorusGeometry(0.19, 0.016, 10, 36).rotateY(PI / 2).rotateZ(-0.5).translate(-0.2, 2.92, 0) as G);
  rear.add(tail.build(fin));

  await breathe();
  /* ---------- Arms, bellcrank, link and bucket ---------- */
  const arms = new THREE.Group();
  const boom = new Kit<Finish>();
  const L = PIN.reach;
  const outline: P2[] = [[-0.18, -0.11], [-0.18, 0.13], [0.1, 0.2], [1.0, 0.32], [1.48, 0.54], [1.8, 0.56], [2.12, 0.36], [2.6, 0.2], [L + 0.12, 0.13], [L + 0.16, -0.06], [L, -0.15], [2.6, -0.1], [1.9, 0.03], [1.52, -0.2], [1.18, -0.2], [0.6, -0.13]];
  for (const z of [-0.51, 0.51]) boom.add("paint", plate(outline, 0.09, z, [[0, 0, 0.08], [L, 0, 0.065]], 0.012));
  const ear: P2[] = [[1.36, 0.06], [1.4, 0.42], [1.62, 0.58], [1.86, 0.57], [1.92, 0.38], [1.7, 0.08]];
  boom.add("paint", bar(0.15, 0.96, 1.5, 0.2, 0, 32), plate(ear, 0.05, -0.15), plate(ear, 0.05, 0.15));
  boom.add("chrome", bar(0.06, 0.4, PIN.crank[0], PIN.crank[1], 0, 24), bar(0.06, 1.24, L, 0, 0, 24), bar(0.05, 1.3, PIN.arm[0], PIN.arm[1], 0, 20));
  for (const s of [-1, 1]) boom.add("black", tube([[0.05, 0.23, s * 0.56], [1.0, 0.35, s * 0.57], [1.5, 0.58, s * 0.4]], 0.014));
  arms.add(boom.build(fin));
  arms.position.set(PIN.tower[0], PIN.tower[1], 0);
  front.add(arms);
  const part = (kit: Kit<Finish>) => {
    const g = kit.build(fin);
    front.add(g);
    return g;
  };
  // Drawn with the pivot at the origin and the foot straight down.
  const crank = part(
    new Kit<Finish>()
      .add("paint", plate([[-0.11, 0.05], [-0.13, 0.46], [-0.1, PIN.top + 0.05], [0, PIN.top + 0.12], [0.1, PIN.top + 0.05], [0.14, 0.4], [0.16, 0], [0.11, -PIN.foot], [0, -PIN.foot - 0.1], [-0.1, -PIN.foot], [-0.16, -0.1]], 0.16, 0, [[0, 0, 0.062], [0, PIN.top, 0.052], [0, -PIN.foot, 0.052]], 0.014))
      .add("chrome", bar(0.05, 0.34, 0, PIN.top, 0, 20), bar(0.05, 0.34, 0, -PIN.foot, 0, 20)),
  );
  const rod = part(new Kit<Finish>().add("paint", ...[-0.12, 0.12].map((z) => plate([[-0.09, -0.09], [-0.09, 0.09], [PIN.link + 0.09, 0.08], [PIN.link + 0.09, -0.08]], 0.05, z, [[0, 0, 0.052], [PIN.link, 0, 0.052]], 0.01))).add("chrome", bar(0.05, 0.34, PIN.link, 0, 0, 20)));
  /** A cylinder: its barrel turns on one pin, its rod on the other, and the rod slides in the barrel. */
  const ram = (bore: number, closed: number, z: number) => {
    const barrel = part(
      new Kit<Finish>().add("paint", turned([[0.03, -bore * 1.3], [bore * 1.25, -bore * 1.3], [bore * 1.25, bore * 1.3], [0.03, bore * 1.3]], 24), bar(bore, closed - 0.22, 0, 0, 0, 28).rotateY(PI / 2).translate((closed - 0.22) / 2 + 0.06, 0, 0), bar(bore * 1.16, 0.09, 0, 0, 0, 28).rotateY(PI / 2).translate(closed - 0.12, 0, 0)).add("black", tube([[0.16, bore + 0.03, 0], [closed - 0.2, bore + 0.03, 0]], 0.014)),
    );
    const shaft = part(new Kit<Finish>().add("chrome", bar(bore * 0.56, closed - 0.16, 0, 0, 0, 24).rotateY(PI / 2).translate(-(closed - 0.16) / 2 - bore, 0, 0)).add("paint", turned([[0.03, -bore * 1.1], [bore * 1.05, -bore * 1.1], [bore * 1.05, bore * 1.1], [0.03, bore * 1.1]], 24)));
    return (a: P2, b: P2) => {
      const turn = Math.atan2(b[1] - a[1], b[0] - a[0]);
      barrel.position.set(a[0], a[1], z);
      shaft.position.set(b[0], b[1], z);
      barrel.rotation.z = shaft.rotation.z = turn;
    };
  };
  const oil = cylinders();
  // Bore from the area of oil that lifts, and as long as the machine lets each be at its shortest.
  const tiltRam = ram(Math.sqrt(oil.tilt[0]! / PI) * 1.12, oil.tilt[2]! - 0.04, 0);
  const liftRams = [-0.66, 0.66].map((z) => ram(Math.sqrt(oil.lift[0]! / 2 / PI) * 1.12, oil.lift[2]! - 0.04, z));
  await breathe();
  // Bucket, from its hinge pin: the shell that the stones lie in, its sides, a bolt-on edge, and the bars of
  // the guard above it.
  const bucket = new THREE.Group();
  const pail = new Kit<Finish>();
  const wide = BUCKET_WIDE;
  const thick = 0.03;
  const outside = SHELL.map(([x, y], i): P2 => {
    const [p, q] = [SHELL[Math.max(0, i - 1)]!, SHELL[Math.min(SHELL.length - 1, i + 1)]!];
    const l = far(p, q);
    return [x - ((q[1] - p[1]) / l) * thick, y + ((q[0] - p[0]) / l) * thick];
  });
  pail.add("worn", plate([...SHELL, ...[...outside].reverse()], wide, 0, [], 0.004));
  for (const z of [-1, 1]) pail.add("paint", plate([[1.5, -0.292], [1.27, 0.12], [1.02, 0.6], [0.74, 1.02], [0.24, 1.04], ...[...outside].reverse(), [1.44, -0.298]], 0.04, z * (wide / 2 + 0.02), [], 0.006));
  const [ex, ey] = EDGE;
  pail.add("worn", plate([[ex - 0.46, ey - 0.012], [ex - 0.46, ey + 0.03], [ex - 0.09, ey + 0.032], [ex, ey + 0.004], [ex, ey - 0.004], [ex - 0.06, ey - 0.012]], wide + 0.08, 0, [], 0.003));
  for (let i = 0; i < 12; i++) pail.add("frame", bar(0.022, 0.02, 0, 0, 0, 12).rotateX(PI / 2).translate(ex - 0.26, ey + 0.036, (i / 11 - 0.5) * (wide - 0.3)));
  const [g0, g1] = GUARD;
  const slope = Math.atan2(g1[1] - g0[1], g1[0] - g0[0]);
  const bars = Math.ceil(wide / 0.19);
  for (let i = 0; i <= bars; i++) pail.add("paint", slab(far(g0, g1), 0.05, 0.03, 0, 0, 0, 0.004).rotateZ(slope).translate((g0[0] + g1[0]) / 2 - 0.02, (g0[1] + g1[1]) / 2 + 0.03, (i / bars - 0.5) * (wide - 0.04)));
  for (const [x, y] of [g0, g1]) pail.add("paint", slab(0.07, 0.07, wide, x, y + 0.03, 0, 0.008));
  for (const z of [-0.61, -0.41, 0.41, 0.61]) pail.add("paint", plate([[-0.1, -0.08], [0.02, -0.13], [0.26, -0.25], [0.12, -0.05], [0.1, 0.4], [0.02, 0.14], [-0.08, 0.09]], 0.05, z, [[0, 0, 0.062]], 0.006));
  for (const z of [-0.2, 0.2]) pail.add("paint", plate([[-0.2, 0.42], [-0.18, 0.58], [0.14, 0.86], [0.1, 0.5], [0.09, 0.16]], 0.05, z, [[PIN.bucket[0], PIN.bucket[1], 0.052]], 0.006));
  bucket.add(pail.build(fin));
  const cargo = heapOn(bake, { long: wide - 0.1, wide: 1.5, colour: stone, seed: 91 });
  const load = new THREE.Group();
  cargo.group.rotation.y = PI / 2;
  load.add(cargo.group);
  bucket.add(load);
  front.add(bucket);

  return {
    group,
    /** Where the front axle's middle is and which way the front frame faces is up to `group`. */
    pose(m: Loading) {
      const k = linkage(m.lift, m.curl);
      arms.rotation.z = m.lift;
      crank.position.set(k.crank[0], k.crank[1], 0);
      crank.rotation.z = Math.atan2(k.top[1] - k.crank[1], k.top[0] - k.crank[0]) - PI / 2;
      rod.position.set(k.foot[0], k.foot[1], 0);
      rod.rotation.z = Math.atan2(k.pull[1] - k.foot[1], k.pull[0] - k.foot[0]);
      bucket.position.set(k.hinge[0], k.hinge[1], 0);
      bucket.rotation.z = m.curl;
      tiltRam(PIN.tilt, k.top);
      for (const r of liftRams) r(PIN.lift, k.arm);
      rear.rotation.y = m.bend;
      body.position.y = m.rise ?? 0;
      body.rotation.z = m.pitch ?? 0;
      for (const w of spun) w.rotation.z = -m.gone / F.roll.value;
      load.visible = m.full > 0.02;
      if (load.visible) {
        // It was levelled with the bucket rolled back. It turns with the bucket until its top is as
        // steep as stone will stand, and then it runs out.
        const rest = -0.73;
        const lean = Math.max(rest, Math.min(0.2, -REPOSE - m.curl));
        load.rotation.z = m.curl + rest < -REPOSE ? lean : rest;
        load.position.set(0.7, 0.24, 0);
        cargo.fill(m.full, -0.55, 0.36);
      }
    },
  };
}

/* ---------- Work ---------- */
export interface Work extends Loading {
  x: number;
  z: number;
  /** Which way the front frame faces, about y. */
  turn: number;
  /** How much of this bucket has gone over the side, from 0 to 1, and seconds since it began to. */
  given: number;
  pouring: number;
}
const ease = (t: number) => {
  const u = Math.min(1, Math.max(0, t));
  return u * u * (3 - 2 * u);
};
const ROLLED = racked(CARRY);
/**
 * One round between a pile and a truck along a Y: into the pile, back up the arm, across to the truck
 * with the arms rising, over the side, and home. `pile` and `side` are the z of the front axle at
 * either end, and `x` the line both ends lie on. Both axles keep to the curve.
 */
export function round(x: number, pile: number, side: number) {
  const mid = (pile + side) / 2;
  const reach = Math.abs(side - pile) / 2;
  const r = Math.min(6, reach);
  const quarter = (r * PI) / 2;
  const long = quarter + reach - r;
  const point = (s: number, way: number) => {
    if (s <= 0) return [x + r - s, mid, 0] as const;
    if (s < quarter) return [x + r - r * Math.sin(s / r), mid + way * r * (1 - Math.cos(s / r)), s / r] as const;
    return [x, mid + way * (r + s - quarter), PI / 2] as const;
  };
  const leg = (long * 1.5) / 2.9;
  const times = [4, leg, leg * 1.15, 2.3, leg, leg];
  const total = times.reduce((a, b) => a + b, 0);
  return {
    total,
    at(time: number): Work {
      let [t, k] = [Math.min(Math.max(time, 0), total - 1e-6), 0];
      while (t >= times[k]!) t -= times[k++]!;
      const u = t / times[k]!;
      const e = ease(u);
      // Where it is on which arm, how far it has rolled since the round began, and what the arms do.
      let [s, way, lift, curl, full, given, pouring] = [long, -1, LOW, 0, 1, 0, 0];
      if (k === 0) {
        s = long - 1.3 * (1 - ease(t / 2.4));
        curl = ROLLED * ease((t - 1.7) / 2.1);
        lift = LOW + (CARRY - LOW) * ease((t - 1.9) / 2);
        full = ease((t - 0.5) / 2.8);
      } else if (k === 1) {
        [s, curl, lift] = [long * (1 - e), ROLLED, CARRY];
      } else if (k === 2) {
        [s, way, curl, lift] = [long * e, 1, ROLLED, CARRY + (HIGH - CARRY) * ease(u * 1.05)];
      } else if (k === 3) {
        curl = ROLLED + (TIPPED - ROLLED) * ease(t / 1.7);
        given = ease((t - 0.85) / 1.3);
        [way, lift, full, pouring] = [1, HIGH, 1 - given, Math.max(0, t - 0.85)];
      } else if (k === 4) {
        [s, way, given, full] = [long * (1 - e), 1, 1, 0];
        lift = HIGH + (LOW - HIGH) * ease((u - 0.15) / 0.85);
        curl = Math.max(TIPPED * (1 - ease(u * 1.1)), stop(lift));
      } else [s, given, full] = [(long - 1.3) * e, 1, 0];
      const [fx, fz, a] = point(s, way);
      const [rx, rz] = point(s - BASE, way);
      const [cx, cz] = [-Math.cos(a), way * Math.sin(a)];
      const [hx, hz] = [fx - (cx * BASE) / 2, fz - (cz * BASE) / 2];
      const turn = Math.atan2(-cz, cx);
      const behind = Math.atan2(-(hz - rz), hx - rx);
      const bend = Math.atan2(Math.sin(behind - turn), Math.cos(behind - turn));
      return { x: fx, z: fz, turn, gone: s, bend, lift, curl, full, given, pouring };
    },
  };
}
/** Where the bucket's lip is, forward of the front axle and up, for stone that runs off it. */
export function lip(lift: number, curl: number): P2 {
  return plus(linkage(lift, curl).hinge, turnBy(EDGE, curl));
}
