/**
 * A thirty-tonne wheel loader that steers by bending in the middle. Metres: x forward from the front
 * axle, y up, z to the driver's right. Its bucket hangs on a Z-bar: lift arms on a tower, a bellcrank
 * on the arms, a cylinder behind the crank and a link in front of it. Every pin stays where the
 * lengths of the parts allow, so the cylinders' strokes follow from the arm and the bucket.
 */
import * as THREE from "three";
import { heapOn } from "./_load";
import { clad, type Bakery } from "./_matter";
import { bar, beam, bolts, Kit, plate, ring, slab, turned, type G } from "./_parts";
import { loft, tube, type RigFinishes } from "./_rig";
import { REPOSE } from "./_ground";

type P2 = readonly [number, number];
type Finish = keyof RigFinishes | "worn";
const PI = Math.PI;
/** Tyres 29.5R25: outside radius, width and half the track; and the distance between the axles. */
export const LOADER = { tyre: 0.93, wide: 0.75, track: 1.23, base: 3.8 };
const { tyre: R, wide: W, track: T, base: BASE } = LOADER;
/** The linkage. Points on the arm are along it and square to it, those on the bucket from its hinge. */
const PIN = {
  tower: [-0.75, 2.05],
  reach: 2.87,
  crank: [2, 0.46],
  top: 0.6,
  foot: 0.8,
  link: 1.05,
  bucket: [-0.1, 0.52],
  tilt: [-0.98, 2.3],
  lift: [-1.16, 1.02],
  arm: [1.28, 0.02],
} as const;
const turnBy = ([x, y]: P2, a: number): P2 => [x * Math.cos(a) - y * Math.sin(a), x * Math.sin(a) + y * Math.cos(a)];
const plus = (a: P2, b: P2): P2 => [a[0] + b[0], a[1] + b[1]];
const far = (a: P2, b: P2) => Math.hypot(b[0] - a[0], b[1] - a[1]);
/** Where every pin is when the arms stand at `lift` and the bucket's floor at `curl`, both from level. */
export function linkage(lift: number, curl: number) {
  const hinge = plus(PIN.tower, turnBy([PIN.reach, 0], lift));
  const crank = plus(PIN.tower, turnBy(PIN.crank, lift));
  const pull = plus(hinge, turnBy(PIN.bucket, curl));
  // The crank's foot is at once `foot` from the crank and `link` from the bucket's upper pin.
  const d = far(crank, pull);
  const along = (PIN.foot ** 2 - PIN.link ** 2 + d * d) / (2 * d);
  const off = PIN.foot ** 2 - along * along;
  const [ux, uy] = [(pull[0] - crank[0]) / d, (pull[1] - crank[1]) / d];
  const h = Math.sqrt(Math.max(0, off));
  const foot: P2 = [crank[0] + ux * along + uy * h, crank[1] + uy * along - ux * h];
  const top: P2 = [crank[0] - ((foot[0] - crank[0]) * PIN.top) / PIN.foot, crank[1] - ((foot[1] - crank[1]) * PIN.top) / PIN.foot];
  const arm = plus(PIN.tower, turnBy(PIN.arm, lift));
  return { hinge, crank, pull, foot, top, arm, tilt: far(PIN.tilt, top), lift: far(PIN.lift, arm), sound: off > 0 };
}

/** The least the bucket can be tipped with the arms at `lift`: its stops meet the arms. */
export const stop = (lift: number) => -0.18 - Math.min(1, Math.max(0, lift / 0.78)) * 0.62;
export interface Loading {
  /** Distance driven, m, and the bend between the frames, radians. */
  gone: number;
  bend: number;
  lift: number;
  curl: number;
  /** How full the bucket is, from 0 to 1. */
  full: number;
}
export function loader(f: RigFinishes, bake: Bakery, stone = "#a9a294") {
  const fin: Record<Finish, THREE.Material> = { ...f, worn: clad(bake.get("worn", 512), { color: "#b9b2a8", metalness: 0.7, tiles: 0.9, fixed: false, dust: 0.25 }) };
  const group = new THREE.Group();
  const [front, rear] = [new THREE.Group(), new THREE.Group()];
  // The front frame carries its own axle; the rear frame hangs on the hitch halfway between the two.
  rear.position.x = -BASE / 2;
  group.add(front, rear);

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
      w.position.set(axle, R - 0.03, s * T);
      const inner = tyre.clone();
      inner.rotation.y = s > 0 ? 0 : PI;
      w.add(inner);
      w.userData.side = s;
      home.add(w);
      spun.push(w);
    }
  }

  /* ---------- Front frame: axle, tower and the hitch ---------- */
  const y0 = R - 0.03;
  const nose = new Kit<Finish>();
  nose.add("frame", turned([[0.1, -T + 0.2], [0.19, -T + 0.22], [0.2, -0.42], [0.31, -0.24], [0.33, 0.24], [0.2, 0.42], [0.19, T - 0.22], [0.1, T - 0.2]], 32).translate(0, y0, 0));
  const tower: P2[] = [[-1.42, 0.78], [-0.1, 0.72], [0.34, 1.0], [0.3, 1.28], [-0.3, 1.5], [-0.46, 2.24], [-0.78, 2.46], [-1.04, 2.46], [-1.14, 2.3], [-1.2, 1.6], [-1.42, 1.46]];
  for (const z of [-0.4, 0.4]) nose.add("paint", plate(tower, 0.05, z, [[PIN.tower[0], PIN.tower[1], 0.09]], 0.008));
  for (const z of [-0.62, 0.62]) nose.add("paint", plate([[-1.02, 1.5], [-0.42, 1.5], [-0.5, 2.24], [-0.94, 2.24]], 0.05, z, [], 0.008));
  nose.add("paint", slab(1.2, 0.05, 0.84, -0.8, 1.44, 0), slab(0.05, 0.62, 0.8, 0.3, 1.1, 0), slab(0.06, 0.6, 0.8, -1.12, 1.8, 0), slab(1.7, 0.06, 0.84, -0.55, 0.76, 0));
  nose.add("chrome", bar(0.075, 1.36, PIN.tower[0], PIN.tower[1], 0, 24), bar(0.06, 0.92, PIN.tilt[0], PIN.tilt[1], 0, 24), bar(0.055, 1.5, PIN.lift[0], PIN.lift[1], 0, 24));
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

  /* ---------- Rear frame: engine, cab, tanks ---------- */
  const tail = new Kit<Finish>();
  tail.add("frame", turned([[0.1, -T + 0.2], [0.19, -T + 0.22], [0.2, -0.42], [0.31, -0.24], [0.33, 0.24], [0.2, 0.42], [0.19, T - 0.22], [0.1, T - 0.2]], 32).translate(-BASE / 2, y0, 0));
  for (const z of [-0.44, 0.44]) tail.add("paint", plate([[0.32, 0.86], [0.32, 1.34], [-0.4, 1.5], [-4.05, 1.5], [-4.05, 1.1], [-2.6, 0.82]].map(([x, y]) => [x!, y!] as const), 0.05, z, [], 0.008));
  for (const y of [0.9, 1.28]) tail.add("frame", slab(0.6, 0.07, 0.9, 0.02, y, 0));
  tail.add("paint", slab(3.9, 0.05, 0.9, -2.1, 1.5, 0));
  // Hood: rises to the cab and rounds off over the counterweight.
  tail.add("paint", loft([[-3.9, 1.6, 2.12, 0.64, 0.52, 0.17], [-3.86, 1.52, 2.2, 0.71, 0.58, 0.17], [-3.6, 1.5, 2.3, 0.75, 0.63, 0.15], [-2.6, 1.5, 2.42, 0.76, 0.64, 0.13], [-1.34, 1.5, 2.54, 0.76, 0.64, 0.12], [-1.32, 1.5, 2.52, 0.74, 0.62, 0.12]]));
  for (const s of [-1, 1]) {
    for (let i = 0; i < 9; i++) tail.add("black", slab(0.07, 0.5, 0.02, -1.9 - i * 0.12, 1.98, s * 0.735, 0.004).rotateX(0));
    tail.add("black", slab(0.02, 0.4, 0.01, -1.62, 1.95, s * 0.74, 0.003), slab(0.7, 0.02, 0.02, -3.2, 1.98, s * 0.735, 0.004));
    // Rear fenders, steps and the platforms beside the cab.
    const arc: P2[] = [];
    for (let i = 0; i <= 14; i++) arc.push([-BASE / 2 + Math.cos(0.75 + (i / 14) * 1.75) * (R + 0.14), y0 + Math.sin(0.75 + (i / 14) * 1.75) * (R + 0.14)]);
    tail.add("black", plate([...arc, ...arc.map(([x, y]) => [-BASE / 2 + (x + BASE / 2) * 0.965, y0 + (y - y0) * 0.965] as const).reverse()], W + 0.02, s * T, [], 0.01));
    tail.add("paint", slab(1.35, 0.06, 0.62, -0.32, 1.72, s * 0.98));
    tail.add("paint", slab(0.62, 0.62, 0.42, -0.42, 1.38, s * 0.86, 0.04));
    for (let i = 0; i < 4; i++) tail.add("frame", slab(0.34, 0.035, 0.24, 0.12 - i * 0.05, 0.56 + i * 0.31, s * (1.24 - i * 0.03)));
    for (const x of [-0.06, 0.3]) tail.add("frame", beam([x - 0.02, 0.52, s * 1.24], [x - 0.16, 1.7, s * 1.16], 0.05, "box"));
    tail.add("black", tube([[0.34, 1.75, s * 1.27], [0.33, 2.75, s * 1.22], [0.18, 2.85, s * 1.2]], 0.018), tube([[-0.98, 1.75, s * 1.27], [-0.98, 2.62, s * 1.27], [-0.4, 2.62, s * 1.27], [-0.4, 1.75, s * 1.27]], 0.018));
    tail.add("lamp", slab(0.02, 0.12, 0.16, -3.92, 2.02, s * 0.36, 0.006));
    tail.add("red", slab(0.02, 0.1, 0.2, -4.17, 1.42, s * 0.88, 0.006));
  }
  // Radiator grille, counterweight, stack and air intake.
  for (let i = 0; i < 8; i++) tail.add("black", slab(0.02, 0.03, 0.92, -3.905, 1.68 + i * 0.05, 0, 0.004));
  const weight: P2[] = [[-3.7, 1.0], [-3.7, 1.56], [-4.16, 1.56], [-4.16, 1.18], [-4.0, 1.0]];
  tail.add("paint", plate(weight, 2.3, 0, [], 0.04));
  tail.add("chrome", tube([[-2.0, 2.4, 0.3], [-2.0, 3.0, 0.3], [-2.1, 3.16, 0.3]], 0.055, 16));
  tail.add("black", turned([[0.02, -0.17], [0.13, -0.17], [0.13, 0.12], [0.17, 0.13], [0.17, 0.17], [0.02, 0.2]], 28).rotateX(-PI / 2).translate(-1.75, 2.72, -0.32), bar(0.09, 0.4, 0, 0, 0, 20).rotateX(PI / 2).translate(-2.0, 2.62, 0.3));
  // Cab: four posts, a floor, a roof that overhangs, and glass between.
  const cab = { x0: -1.2, x1: 0.24, low: 1.74, sill: 2.16, high: 3.42, w: 0.76 };
  tail.add("paint", slab(cab.x1 - cab.x0, 0.44, cab.w * 2, (cab.x0 + cab.x1) / 2, cab.low + 0.2, 0, 0.03));
  for (const s of [-1, 1]) {
    tail.add("black", beam([cab.x1 + 0.02, cab.sill - 0.02, s * cab.w], [cab.x1 - 0.12, cab.high, s * (cab.w - 0.05)], 0.09, "box"), beam([cab.x0, cab.sill - 0.02, s * cab.w], [cab.x0 + 0.04, cab.high, s * (cab.w - 0.05)], 0.1, "box"), beam([-0.62, cab.sill, s * cab.w], [-0.62, cab.high, s * (cab.w - 0.05)], 0.05, "box"));
    tail.add("glass", slab(0.72, 1.18, 0.012, -0.2, 2.76, s * (cab.w - 0.03), 0.003).rotateX(0), slab(0.52, 1.18, 0.012, -0.9, 2.76, s * (cab.w - 0.03), 0.003));
    tail.add("black", tube([[cab.x1 - 0.08, 3.34, s * 0.72], [cab.x1 + 0.2, 3.3, s * 1.05]], 0.016), slab(0.05, 0.36, 0.2, cab.x1 + 0.22, 3.06, s * 1.1, 0.02));
  }
  tail.add("glass", slab(0.012, 1.24, cab.w * 2 - 0.1, 0, 0, 0, 0.003).rotateZ(0.105).translate(cab.x1 - 0.04, 2.78, 0), slab(0.012, 1.14, cab.w * 2 - 0.1, cab.x0 + 0.02, 2.78, 0, 0.003));
  tail.add("paint", loft([[cab.x0 - 0.16, 3.42, 3.54, 0.78, 0.7, 0.05], [cab.x0 - 0.1, 3.4, 3.6, 0.82, 0.74, 0.06], [cab.x1 + 0.06, 3.4, 3.6, 0.82, 0.74, 0.06], [cab.x1 + 0.22, 3.43, 3.54, 0.78, 0.7, 0.05]]));
  tail.add("lamp", ...[-0.5, -0.24, 0.24, 0.5].map((z) => slab(0.05, 0.09, 0.15, cab.x1 + 0.22, 3.62, z, 0.01)));
  tail.add("amber", turned([[0, -0.05], [0.055, -0.05], [0.05, 0.05], [0, 0.07]], 20).rotateX(-PI / 2).translate(-1.05, 3.67, 0.4));
  // Seat, column and a driver-side console, seen through the glass.
  tail.add("black", slab(0.46, 0.14, 0.5, -0.66, 2.3, 0, 0.05), slab(0.14, 0.72, 0.48, -0.92, 2.66, 0, 0.05), slab(0.1, 0.5, 0.1, -0.12, 2.36, 0, 0.03), slab(0.5, 0.1, 0.12, -0.6, 2.52, 0.34, 0.03));
  tail.add("black", new THREE.TorusGeometry(0.19, 0.016, 10, 36).rotateY(PI / 2).rotateZ(-0.5).translate(-0.22, 2.68, 0) as G);
  rear.add(tail.build(fin));

  /* ---------- Arms, bellcrank, link and bucket ---------- */
  const arms = new THREE.Group();
  const boom = new Kit<Finish>();
  const L = PIN.reach;
  const outline: P2[] = [[-0.17, -0.1], [-0.17, 0.12], [0.1, 0.19], [1.1, 0.3], [1.75, 0.5], [2.02, 0.5], [2.4, 0.26], [L + 0.12, 0.13], [L + 0.15, -0.06], [L, -0.15], [2.4, -0.1], [1.9, 0.08], [1.4, -0.14], [1.1, -0.14], [0.6, -0.12]];
  for (const z of [-0.51, 0.51]) boom.add("paint", plate(outline, 0.09, z, [[0, 0, 0.08], [L, 0, 0.065]], 0.012));
  boom.add("paint", bar(0.15, 0.96, 1.72, 0.24, 0, 32), plate([[1.62, 0.08], [1.62, 0.44], [1.9, 0.6], [2.08, 0.58], [2.14, 0.4], [1.94, 0.12]], 0.05, -0.15), plate([[1.62, 0.08], [1.62, 0.44], [1.9, 0.6], [2.08, 0.58], [2.14, 0.4], [1.94, 0.12]], 0.05, 0.15));
  boom.add("chrome", bar(0.06, 0.4, PIN.crank[0], PIN.crank[1], 0, 24), bar(0.06, 1.24, L, 0, 0, 24), bar(0.05, 1.3, PIN.arm[0], PIN.arm[1], 0, 20));
  for (const s of [-1, 1]) boom.add("black", tube([[0.05, 0.22, s * 0.56], [1.1, 0.34, s * 0.57], [1.72, 0.55, s * 0.4]], 0.014));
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
  const tiltRam = ram(0.105, 0.94, 0);
  const liftRams = [-0.66, 0.66].map((z) => ram(0.09, 0.98, z));
  // Bucket, from its hinge pin: a rolled back, side plates, a cutting edge and teeth.
  const bucket = new THREE.Group();
  // The shell stands in front of its hinges.
  const [pail, ears] = [new Kit<Finish>(), new Kit<Finish>()];
  const wide = 3.4;
  const shape: P2[] = [[1.42, -0.36], [0.35, -0.36], [0.08, -0.3], [-0.08, -0.12], [-0.13, 0.16], [-0.06, 0.52], [0.12, 0.82], [0.3, 0.98]];
  const skin = [...shape, ...shape.map(([x, y], i) => {
    const [p, q] = [shape[Math.max(0, i - 1)]!, shape[Math.min(shape.length - 1, i + 1)]!];
    const l = far(p, q);
    return [x + ((q[1] - p[1]) / l) * 0.03, y - ((q[0] - p[0]) / l) * 0.03] as const;
  }).reverse()];
  pail.add("worn", plate(skin, wide, 0, [], 0.004));
  for (const z of [-wide / 2, wide / 2]) pail.add("paint", plate([[1.36, -0.37], [0.35, -0.38], [0.06, -0.32], [-0.1, -0.13], [-0.15, 0.16], [-0.08, 0.53], [0.1, 0.84], [0.3, 1.0], [0.52, 0.72], [1.2, -0.1]], 0.035, z, [], 0.006));
  pail.add("worn", plate([[1.3, -0.41], [1.3, -0.35], [1.6, -0.385], [1.62, -0.4]], wide + 0.05, 0, [], 0.004));
  for (let i = 0; i < 8; i++) {
    const z = -wide / 2 + 0.12 + (i * (wide - 0.24)) / 7;
    pail.add("worn", plate([[1.42, -0.44], [1.42, -0.32], [1.58, -0.34], [1.76, -0.4], [1.76, -0.42]], 0.11, z, [], 0.01));
  }
  for (const z of [-0.61, -0.41, 0.41, 0.61]) ears.add("paint", plate([[-0.1, -0.08], [0.02, -0.14], [0.3, -0.3], [0.14, 0.44], [0.04, 0.16], [-0.08, 0.09]], 0.05, z, [[0, 0, 0.062]], 0.006));
  for (const z of [-0.2, 0.2]) ears.add("paint", plate([[-0.2, 0.44], [-0.18, 0.62], [0.28, 0.9], [0.16, 0.5], [0.12, 0.16]], 0.05, z, [[PIN.bucket[0], PIN.bucket[1], 0.052]], 0.006));
  const shell = pail.build(fin);
  shell.position.x = 0.24;
  bucket.add(shell, ears.build(fin));
  const cargo = heapOn(bake, { long: wide - 0.12, wide: 1.6, colour: stone, seed: 91 });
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
      for (const w of spun) w.rotation.z = -m.gone / R;
      load.visible = m.full > 0.02;
      if (load.visible) {
        // It was levelled with the bucket rolled back. It turns with the bucket until its top is as
        // steep as stone will stand, and then it runs out.
        const rest = -0.73;
        const lean = Math.max(rest, Math.min(0.2, -REPOSE - m.curl));
        load.rotation.z = m.curl + rest < -REPOSE ? lean : rest;
        load.position.set(0.76, 0.2, 0);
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
const [LOW, HIGH, ROLLED, TIPPED] = [-0.611, 0.94, 0.73, -0.79];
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
        lift = LOW + 0.12 * ease((t - 1.9) / 2);
        full = ease((t - 0.5) / 2.8);
      } else if (k === 1) {
        [s, curl, lift] = [long * (1 - e), ROLLED, LOW + 0.12];
      } else if (k === 2) {
        [s, way, curl, lift] = [long * e, 1, ROLLED, LOW + 0.12 + (HIGH - LOW - 0.12) * ease(u * 1.05)];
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
  return plus(linkage(lift, curl).hinge, turnBy([1.7, -0.36], curl));
}
