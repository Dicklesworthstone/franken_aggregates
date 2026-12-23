/**
 * The haul truck at the hopper, a rigid 38-tonne Caterpillar 770G drawn to the sizes in its brochure, and the
 * pad and block wall that it backs up to. Metres; x runs back from the rear axle toward the tail, y up from
 * the ground, z toward the driver's left, which is also the reader's side.
 *
 * The body is held part way up, where loose rock only just slides on steel. The stones that leave it are
 * frankensim's: they slide down the same floor (`BODY` in `_plan.ts`), fall off the tail and land in the hopper.
 * The load they come out from under is drawn at the slope that loose rock keeps, and does not move.
 */
import * as THREE from "three";
import { HAULER_FACTS as H } from "../measured";
import { field, REPOSE, scatter, strewn } from "./_ground";
import { breathe, clamp, rng } from "./lib";
import { clad, type Bakery } from "./_matter";
import { bar, beam, bolts, grating, Kit, plate, rail, ring, slab, turned, type G } from "./_parts";
import { COURSES, HOP, PAD, PARKED, raised, SPOUT, TRUCK } from "./_plan";
import { loft, rigFinishes, tube, type RigFinish } from "./_rig";

type P2 = readonly [number, number];
type Finish = RigFinish | "worn";
const { PI } = Math;
const [AXLE, NOSE] = [H.loaded.value, H.tail.value - H.long.value];
const [LIP, HEEL, RAIL] = [TRUCK.lip, TRUCK.heel, H.rail.value];
const [IN, OUT] = [H.inside.value / 2, H.outside.value / 2];
/** Top of the front wall, and the front of the canopy over the cab. */
const [BROW, PEAK] = [[H.tail.value - H.bed.value, RAIL], [H.tail.value - H.roof.value, H.canopy.value]] as const;
/** Height of the floor as it lies when the body is down. */
const floorAt = (x: number) => HEEL[1] + ((x - HEEL[0]) * (LIP[1] - HEEL[1])) / (LIP[0] - HEEL[0]);

/** Sheet steel from one line across the truck to another; it lies `off` to the left of the way it runs. */
const sheet = (a: P2, b: P2, thick: number, wide: number, off = 0, z = 0): G => {
  const long = Math.hypot(b[0] - a[0], b[1] - a[1]);
  return slab(long, thick, wide, 0, off, z, 0.004).rotateZ(Math.atan2(b[1] - a[1], b[0] - a[0])).translate((a[0] + b[0]) / 2, (a[1] + b[1]) / 2, 0);
};
/** A cylinder with its rod run out: the barrel takes `share` of the way. */
const ram = (kit: Kit<Finish>, a: readonly [number, number, number], b: readonly [number, number, number], r: number, share: number) => {
  const at = (k: number) => [0, 1, 2].map((i) => a[i]! + (b[i]! - a[i]!) * k) as [number, number, number];
  kit.add("paint", tube([a, at(share)], r, 18), tube([at(share - 0.05), at(share)], r * 1.16, 18));
  kit.add("chrome", tube([at(share), b], r * 0.72, 18));
  for (const p of [a, b]) kit.add("frame", bar(r * 0.95, r * 2.6, ...p));
};

/** Tyre, rim and hub about z, with the outside toward +z. */
function tyre(kind: "front" | "rear") {
  const [R, half] = [H.tire.value, H.wide.value / 2];
  const kit = new Kit<Finish>();
  const side: P2[] = [[0.425, -half + 0.05], [0.47, -half + 0.012], [0.62, -half], [R - 0.17, -half + 0.008], [R - 0.075, -half + 0.05], [R - 0.058, -half + 0.09]];
  kit.add("rubber", turned([...side, ...side.map(([r, z]) => [r, -z] as const).reverse()], 72));
  // Rock tread: deep blocks that lean, one side half a pitch behind the other.
  const N = 26;
  for (let i = 0; i < N; i++) {
    for (const s of [-1, 1]) {
      const block = slab(0.155, 0.075, half * 0.98, 0, 0, 0, 0.014).rotateY(s * 0.34).translate(0, R - 0.0375, (s * half) / 2);
      kit.add("rubber", block.rotateZ(((i + (s > 0 ? 0.5 : 0)) / N) * PI * 2));
      const shoulder = slab(0.12, 0.13, 0.05, 0, R - 0.115, s * (half - 0.012), 0.012);
      kit.add("rubber", shoulder.rotateZ(((i + (s > 0 ? 0.5 : 0)) / N) * PI * 2));
    }
  }
  // Five-piece rim: flange, lock ring, and the well that the disc or the final drive is bolted in.
  kit.add("paint", turned([[0.4, -half + 0.06], [0.475, -half + 0.03], [0.475, -half + 0.055], [0.43, -half + 0.08], [0.43, half - 0.08], [0.475, half - 0.055], [0.475, half - 0.03], [0.44, half - 0.035], [0.4, half - 0.06], [0.39, 0]], 56));
  if (kind === "front") {
    const holes = ring(0.29, 8).map(([x, y]) => [x, y, 0.052] as [number, number, number]);
    kit.add("paint", plate(ring(0.4, 56), 0.03, 0.12, holes));
    kit.add("paint", turned([[0, 0.235], [0.09, 0.235], [0.115, 0.215], [0.13, 0.15], [0.2, 0.145], [0.2, 0.1], [0, 0.1]], 36));
    kit.add("grey", ...bolts(0.026, ring(0.355, 20), 0.138), ...bolts(0.016, ring(0.165, 12), 0.15));
    kit.add("frame", turned([[0.05, -0.2], [0.3, -0.2], [0.32, 0.08], [0.05, 0.08]], 36));
  } else {
    // The outer planetary turns inside the rim.
    kit.add("paint", turned([[0, 0.16], [0.15, 0.16], [0.17, 0.145], [0.26, 0.14], [0.285, 0.115], [0.3, -0.06], [0.39, -0.08], [0.39, -0.12], [0, -0.12]], 48));
    kit.add("grey", ...bolts(0.022, ring(0.225, 16), 0.143), ...bolts(0.026, ring(0.35, 22), -0.066), bar(0.035, 0.03, 0, 0, 0.17, 6));
  }
  return kit;
}

/** Everything of the body, as it lies when it is down. */
function tray(kit: Kit<Finish>) {
  // Floor and front wall: worn inside, painted under.
  kit.add("worn", sheet(HEEL, LIP, 0.012, IN * 2, -0.006), sheet(HEEL, BROW, 0.01, IN * 2, -0.006));
  kit.add("paint", sheet(HEEL, LIP, 0.012, OUT * 2, -0.02), sheet(HEEL, BROW, 0.012, OUT * 2, 0.012));
  // The tail: a box beam under the end of the floor.
  kit.add("paint", slab(0.2, TRUCK.brow - 0.03, OUT * 2, LIP[0] - 0.1, LIP[1] - 0.026 - (TRUCK.brow - 0.03) / 2, 0, 0.012));
  const BACK: P2 = [1.46, RAIL];
  const TAIL: P2 = [LIP[0] - 0.03, LIP[1] + 0.13];
  for (const s of [1, -1]) {
    const outline: P2[] = [HEEL, LIP, TAIL, BACK, BROW];
    kit.add("worn", plate(outline, 0.004, s * (IN - 0.002)));
    kit.add("paint", plate(outline, 0.012, s * (IN + 0.008)));
    // Top rail, the rail down to the tail, the beam along the floor and three upright ribs.
    const z = (s * (IN + OUT)) / 2;
    const wide = OUT - IN;
    kit.add("paint", slab(BACK[0] - BROW[0] + 0.3, 0.17, wide, (BACK[0] + BROW[0] - 0.3) / 2, RAIL - 0.085, z, 0.014));
    kit.add("paint", sheet(BACK, TAIL, 0.14, wide, -0.07, z));
    kit.add("paint", sheet([HEEL[0] + 0.05, HEEL[1]], [LIP[0] - 0.15, LIP[1] - 0.02], 0.15, wide, 0.06, z));
    for (const [top, foot, w] of [[-1.24, -1.04, 0.24], [0.56, 0.74, 0.22], [-2.62, -2.36, 0.2]] as const) kit.add("paint", sheet([top, RAIL - 0.15], [foot, floorAt(foot)], w, wide * 0.8, 0, z));
  }
  // Bolsters across the floor, two long beams along it, and the ears of the hinge.
  for (let x = -2.2; x < 2.3; x += 0.56) kit.add("paint", slab(0.15, 0.17, OUT * 2 - 0.1, 0, -0.11, 0, 0.01).rotateZ(Math.atan2(LIP[1] - HEEL[1], LIP[0] - HEEL[0])).translate(x, floorAt(x), 0));
  const [px, py] = TRUCK.pin;
  for (const s of [1, -1]) {
    kit.add("paint", sheet([-2.35, floorAt(-2.35) - 0.3], [1.5, floorAt(1.5) - 0.28], 0.24, 0.16, 0, s * 0.42));
    for (const z of [0.3, 0.54]) kit.add("paint", plate([[px - 0.42, floorAt(px - 0.42) - 0.2], [px + 0.5, floorAt(px + 0.5) - 0.2], [px + 0.17, py - 0.12], [px - 0.13, py - 0.13]], 0.05, s * z, [[px, py, 0.07]], 0.006));
  }
  // Front wall: uprights and two rails across.
  for (const z of [-1.6, -0.95, -0.32, 0.32, 0.95, 1.6]) kit.add("paint", sheet([HEEL[0] - 0.04, HEEL[1] + 0.04], [BROW[0] - 0.04, BROW[1] - 0.06], 0.11, 0.12, 0.06, z));
  for (const k of [0.35, 0.72]) kit.add("paint", bar(0.055, OUT * 2 - 0.1, HEEL[0] + (BROW[0] - HEEL[0]) * k - 0.13, HEEL[1] + (BROW[1] - HEEL[1]) * k, 0, 6));
  // Canopy: it leans forward from the wall, then runs level over the cab.
  const [KNEE, CREST] = [[-3.72, 3.9], [-3.98, 4.06]] as const satisfies readonly P2[];
  const roof: P2[] = [BROW, KNEE, CREST, PEAK];
  roof.slice(1).forEach((to, i) => kit.add("paint", sheet(to, roof[i]!, 0.014, OUT * 2, -0.007)));
  for (const s of [1, -1]) kit.add("paint", plate([[BROW[0] + 0.1, RAIL], KNEE, CREST, PEAK, [PEAK[0], PEAK[1] - 0.17], [CREST[0] + 0.04, CREST[1] - 0.2], [KNEE[0] - 0.02, KNEE[1] - 0.22], [BROW[0] - 0.36, RAIL], [BROW[0] - 0.3, RAIL - 0.16]], 0.05, s * (OUT - 0.025), [], 0.008));
  for (const z of [-1.2, -0.4, 0.4, 1.2]) kit.add("paint", sheet([PEAK[0] + 0.1, PEAK[1] - 0.07], [CREST[0], CREST[1] - 0.07], 0.11, 0.07, 0, z), sheet([CREST[0], CREST[1] - 0.07], [KNEE[0], KNEE[1] - 0.09], 0.11, 0.07, 0, z));
  kit.add("paint", slab(0.09, 0.17, OUT * 2, PEAK[0] + 0.045, PEAK[1] - 0.085, 0, 0.012));
}

/** Frame, axles, engine, deck and cab. */
function chassis(kit: Kit<Finish>) {
  const FRONT = -H.base.value;
  const [px, py] = TRUCK.pin;
  // Two box rails that rise at the back to carry the hinge.
  for (const s of [1, -1]) {
    kit.add("paint", slab(4.9, 0.4, 0.17, -3.2, 1.08, s * 0.42, 0.014));
    kit.add("paint", plate([[-1.0, 0.88], [0.3, 0.88], [0.72, 1.12], [0.72, 1.5], [px + 0.16, py + 0.13], [px - 0.16, py + 0.13], [-0.25, 1.3], [-1.0, 1.28]], 0.17, s * 0.42, [[px, py, 0.07]], 0.012));
    kit.add("red", slab(0.03, 0.12, 0.22, 0.735, 1.32, s * 0.42, 0.006));
    // Rock ejector between the rear pair.
    kit.add("frame", slab(0.06, 0.75, 0.07, 0.35, 1.42, s * 1.268, 0.01));
  }
  kit.add("chrome", bar(0.07, 1.3, px, py, 0, 24));
  for (const x of [-5.2, -2.7, -1.5, 0.45]) kit.add("paint", bar(0.13, 0.84, x, 1.06, 0, 20));
  // Rear axle: the printed clearance is under its middle. A frame ahead of it, and two suspension cylinders.
  const belly = AXLE - H.axle.value;
  kit.add("paint", turned([[0.05, -0.85], [0.2, -0.85], [0.2, -0.42], [belly * 0.93, -0.2], [belly, 0], [belly * 0.93, 0.2], [0.2, 0.42], [0.2, 0.85], [0.05, 0.85]], 36).translate(0, AXLE, 0));
  kit.add("paint", turned([[0.05, 0.1], [0.2, 0.1], [0.24, 0.02], [0.24, -0.02], [0.05, -0.02]], 28).rotateY(-PI / 2).translate(-belly, AXLE, 0));
  kit.add("grey", tube([[-0.5, AXLE + 0.02, 0], [-2.6, 1.02, 0]], 0.07));
  kit.add("paint", beam([-1.5, 1.0, 0], [-0.25, AXLE + 0.12, 0.36], 0.18, "box"), beam([-1.5, 1.0, 0], [-0.25, AXLE + 0.12, -0.36], 0.18, "box"));
  for (const s of [1, -1]) ram(kit, [0.62, 1.42, s * 0.66], [0.24, AXLE - 0.02, s * 0.66], 0.1, 0.6);
  // Front: king-post cylinders, spindles and the steering rams.
  for (const s of [1, -1]) {
    ram(kit, [FRONT + 0.08, 2.0, s * 0.92], [FRONT, AXLE, s * 1.06], 0.15, 0.62);
    kit.add("paint", bar(0.12, 0.5, FRONT, AXLE, s * 1.2, 24), beam([FRONT + 0.06, 1.75, s * 0.45], [FRONT + 0.06, 1.75, s * 0.9], 0.34, "box"), beam([FRONT + 0.06, 1.3, s * 0.45], [FRONT + 0.04, 1.35, s * 0.86], 0.26, "box"));
    ram(kit, [FRONT + 0.75, AXLE + 0.05, s * 0.4], [FRONT + 0.3, AXLE + 0.02, s * 0.98], 0.05, 0.6);
  }
  // Engine, its guard at the printed clearance, transmission and drive shaft.
  kit.add("frame", slab(1.9, 0.95, 0.72, -4.75, 1.62, 0, 0.05), slab(1.4, 0.08, 0.8, -4.7, H.under.value + 0.04, 0, 0.02), slab(1.0, 0.3, 0.6, -4.7, H.under.value + 0.23, 0, 0.05));
  kit.add("grey", turned([[0, -0.5], [0.3, -0.46], [0.34, -0.1], [0.27, 0.42], [0.1, 0.5], [0, 0.5]], 28).rotateY(PI / 2).translate(-3.1, 1.08, 0));
  // Fuel tank on this side, hydraulic tank on the other.
  for (const s of [1, -1]) {
    kit.add("paint", slab(0.94, 0.94, 0.62, -1.93, 1.2, s * 0.98, 0.05));
    kit.add("frame", slab(0.06, 0.98, 0.64, -2.18, 1.2, s * 0.98, 0.01), slab(0.06, 0.98, 0.64, -1.66, 1.2, s * 0.98, 0.01));
    kit.add("grey", bar(0.055, 0.05, -1.95, 1.3, s * 1.31, 20), bar(0.09, 0.02, -1.78, 1.02, s * 1.295, 20));
    kit.add("black", slab(0.5, 0.5, 0.4, -1.1, 1.12, s * 0.95, 0.04));
  }
  // Nose: side panels, radiator and hood.
  for (const s of [1, -1]) {
    kit.add("paint", plate([[-6.02, 1.3], [-5.94, 2.6], [-5.78, 2.8], [-5.2, 2.92], [-5.2, 1.3]], 0.1, s * 0.9, [], 0.02));
    for (let i = 0; i < 6; i++) kit.add("black", slab(0.34, 0.03, 0.012, -5.5, 1.8 + i * 0.09, s * 0.955, 0.004));
  }
  kit.add("black", slab(0.1, 1.32, 1.7, -5.9, 2.0, 0, 0.02), sheet([-5.95, 2.66], [-5.2, 2.9], 0.04, 1.72));
  for (let i = 0; i < 17; i++) kit.add("frame", slab(0.02, 1.18, 0.018, -5.965, 1.98, -0.76 + i * 0.095, 0.004));
  kit.add("frame", sheet([-5.2, 2.9], [-3.4, 2.9], 0.03, 1.7));
  for (const z of [-0.62, -0.46, 0.46, 0.62]) kit.add("lamp", slab(0.02, 0.1, 0.11, -5.985, 2.62, z, 0.008));
  // Bumper with its hooks, and the chocks carried on it.
  kit.add("paint", loft([[-5.98, 0.95, 1.3, 1.25, 1.5, 0.05], [-5.85, 0.88, 1.32, 1.75, 1.86, 0.05], [-5.3, 0.9, 1.32, 1.8, 1.88, 0.05]]));
  for (const s of [1, -1]) kit.add("frame", slab(0.16, 0.14, 0.08, -5.96, 0.86, s * 0.42, 0.03)), kit.add("amber", slab(0.2, 0.34, 0.36, NOSE + 0.1, 1.2, s * 0.26, 0.03));
  // Deck over the front wheels with its fenders, steps and rails.
  for (const s of [1, -1]) {
    const arc: P2[] = [];
    for (let i = 0; i <= 14; i++) arc.push([FRONT + Math.cos(0.5 + (i / 14) * 2.14) * 1.13, AXLE + Math.sin(0.5 + (i / 14) * 2.14) * 1.13]);
    kit.add("black", plate([...arc, ...arc.map(([x, y]) => [FRONT + (x - FRONT) * 0.965, AXLE + (y - AXLE) * 0.965] as const).reverse()], 0.62, s * 1.56, [], 0.012));
    kit.add("paint", slab(2.1, 0.13, 1.02, -4.2, 2.09, s * 1.42, 0.012));
    kit.add("frame", grating(-5.22, -3.18, s > 0 ? 0.94 : -1.9, s > 0 ? 1.9 : -0.94, 2.175));
    for (const x of [-4.95, -4.2]) kit.add("paint", slab(0.6, 0.2, 0.09, x, 2.1, s * 1.94, 0.015));
    kit.add("black", rail([[-5.2, 2.17, s * 0.98], [-5.2, 2.17, s * 1.9], [-3.24, 2.17, s * 1.9]]));
    // Steps climb across the front from the bumper to the deck.
    for (let i = 0; i < 5; i++) kit.add("frame", slab(0.3, 0.035, 0.5, -5.66 + i * 0.07, 1.42 + i * 0.16, s * 1.3, 0.006));
    kit.add("black", tube([[-5.86, 1.32, s * 1.6], [-5.8, 2.25, s * 1.6], [-5.25, 3.1, s * 1.55]], 0.02), tube([[-5.86, 1.32, s * 1.0], [-5.8, 2.25, s * 1.0], [-5.25, 3.1, s * 1.04]], 0.02));
    // Mirrors stand out to the printed width.
    const z = H.mirrors.value / 2;
    kit.add("black", slab(0.09, 0.62, 0.32, -5.22, 3.2, s * (z - 0.16), 0.03), tube([[-5.2, 3.2, s * 1.9], [-5.24, 3.28, s * (z - 0.2)]], 0.022));
    kit.add("chrome", slab(0.012, 0.56, 0.27, -5.17, 3.2, s * (z - 0.16), 0.004));
    kit.add("amber", slab(0.1, 0.09, 0.14, -5.24, 2.74, s * 1.78, 0.02));
    kit.add("lamp", slab(0.03, 0.09, 0.2, -5.28, 2.62, s * 1.74, 0.01));
  }
  // Air cleaners on the far deck, a box on the near one.
  for (const x of [-4.7, -4.2]) kit.add("black", turned([[0, -0.34], [0.17, -0.34], [0.19, -0.3], [0.19, 0.26], [0.13, 0.32], [0, 0.34]], 28).rotateX(-PI / 2).translate(x, 2.55, -1.42));
  kit.add("paint", slab(0.7, 0.42, 0.42, -3.7, 2.4, 1.2, 0.03));
  // Cab: glass inside a rollover frame as high as the brochure has it.
  const cab: P2[] = [[-5.22, 2.94], [-4.76, 3.74], [-4.6, H.cab.value - 0.02], [-3.72, H.cab.value - 0.02], [-3.5, 3.6], [-3.44, 2.94]];
  kit.add("glass", plate(cab.map(([x, y]) => [-4.3 + (x + 4.3) * 0.96, 2.94 + (y - 2.94) * 0.93] as const), 1.6, 0, [], 0.01));
  kit.add("black", slab(1.8, 0.78, 1.72, -4.33, 2.56, 0, 0.03));
  for (const s of [1, -1]) {
    cab.slice(1).forEach((to, i) => kit.add("black", beam([...cab[i]!, s * 0.84], [...to, s * 0.84], i === 2 ? 0.12 : 0.1, "box")));
    kit.add("black", beam([-4.2, 2.94, s * 0.84], [-4.2, H.cab.value - 0.04, s * 0.84], 0.11, "box"));
    kit.add("grey", bar(0.014, 0.05, -4.32, 2.86, s * 0.89));
  }
  kit.add("black", slab(0.98, 0.07, 1.78, -4.16, H.cab.value - 0.035, 0, 0.03));
  kit.add("black", slab(0.05, 0.08, 1.7, -4.77, 3.74, 0, 0.01), slab(0.05, 0.1, 1.7, -5.2, 2.95, 0, 0.01));
  kit.add("amber", turned([[0, 0.16], [0.05, 0.14], [0.06, 0], [0, 0]], 16).rotateX(-PI / 2).translate(-3.95, H.cab.value, 0.6));
}

/** What is left of the load: rock at its own slope over a floor that leans less, each stone the size of those that go in. */
function load(bake: Bakery, small: boolean): THREE.Group {
  const group = new THREE.Group();
  const TOE = 1.25;
  const steep = Math.tan(REPOSE - SPOUT.slope);
  const n = field(31);
  const end = Math.hypot(LIP[0] - HEEL[0], LIP[1] - HEEL[1]) - 0.05;
  const deep = (s: number, z: number) => Math.max(0, s - TOE - 0.5 * (z / IN) ** 2) * steep + (n.fbm(s * 1.3 + 4, z * 1.3 + 4, 3) - 0.5) * 0.22;
  const [u, v] = [[(HEEL[0] - LIP[0]) / (end + 0.05), (HEEL[1] - LIP[1]) / (end + 0.05)], [-(HEEL[1] - LIP[1]) / (end + 0.05), (HEEL[0] - LIP[0]) / (end + 0.05)]] as const;
  const at = (s: number, h: number, z: number) => new THREE.Vector3(LIP[0] + u[0] * s - v[0] * h, LIP[1] + u[1] * s - v[1] * h, z);
  const [ns, nz] = [34, 26];
  const g = new THREE.PlaneGeometry(1, 1, ns, nz);
  const p = g.getAttribute("position") as THREE.BufferAttribute;
  for (let i = 0; i < p.count; i++) {
    const [s, z] = [TOE - 0.1 + (0.5 - p.getX(i)) * (end - TOE + 0.35), p.getY(i) * IN * 2];
    const q = at(s, deep(s, z) - 0.04, z);
    p.setXYZ(i, q.x, q.y, q.z);
  }
  g.computeVertexNormals();
  const bed = new THREE.Mesh(g, clad(bake.get("gravel", 512), { color: "#a89e8f", tiles: 0.9, side: THREE.DoubleSide }));
  bed.castShadow = bed.receiveShadow = true;
  group.add(bed);
  const lots = rng(77);
  const [q, s3, m, c] = [new THREE.Quaternion(), new THREE.Vector3(), new THREE.Matrix4(), new THREE.Color()];
  for (const chip of strewn()) {
    const each = small ? 45 : 80;
    const mesh = new THREE.InstancedMesh(chip, clad(bake.get("stone", 512), { color: "#c4bbad", tiles: 1.5, fixed: false }), each);
    for (let i = 0; i < each; i++) {
      const [s, z] = [TOE + 0.1 + (end - TOE) * lots(), (lots() - 0.5) * (IN * 2 - 0.3)];
      const size = i % 3 ? 0.08 + lots() * 0.12 : 0.2 + lots() * 0.2;
      q.set(lots() - 0.5, lots() - 0.5, lots() - 0.5, lots() - 0.5).normalize();
      mesh.setMatrixAt(i, m.compose(at(s, Math.max(size * 0.45, deep(s, z)), z), q, s3.setScalar(size)));
      mesh.setColorAt(i, c.setScalar(0.72 + lots() * 0.5));
    }
    mesh.castShadow = mesh.receiveShadow = true;
    group.add(mesh);
  }
  return group;
}

export async function hauler(bake: Bakery, small = false): Promise<THREE.Group> {
  const f: Record<Finish, THREE.Material> = {
    ...rigFinishes(bake, "#dca21f", small),
    paint: clad(bake.get("paint", small ? 512 : 1024), { color: "#d8920c", tiles: 0.8, dust: 0.26, dustColour: "#b3a690", clearcoat: 0.3, clearcoatRoughness: 0.45 }),
    worn: clad(bake.get("worn", 512), { color: "#a9a298", metalness: 0.75, tiles: 0.7, dust: 0.45 }),
  };
  const truck = new THREE.Group();
  const frame = new Kit<Finish>();
  chassis(frame);
  const [px, py] = TRUCK.pin;
  // Two-stage hoists from the frame to the long beams of the body.
  for (const s of [1, -1]) {
    const foot = [-1.62, 0.86, s * 0.62] as const;
    const head = [...raised([-1.0, floorAt(-1.0) - 0.22]), s * 0.62] as const;
    const at = (k: number) => foot.map((v, i) => v + (head[i]! - v) * k) as [number, number, number];
    frame.add("paint", tube([foot, at(0.5)], 0.115, 20), tube([at(0.46), at(0.5)], 0.13, 20));
    frame.add("chrome", tube([at(0.5), at(0.8)], 0.09, 20), tube([at(0.8), head], 0.066, 20));
    for (const p of [foot, head]) frame.add("frame", bar(0.1, 0.24, ...p));
  }
  truck.add(frame.build(f));
  await breathe();
  const bodyKit = new Kit<Finish>();
  tray(bodyKit);
  const inside = bodyKit.build(f);
  await breathe();
  inside.add(load(bake, small));
  await breathe();
  inside.position.set(-px, -py, 0);
  const body = new THREE.Group();
  body.add(inside);
  body.position.set(px, py, 0);
  body.rotation.z = -TRUCK.held;
  truck.add(body);
  // Wheels: one each side in front, a pair behind out to the printed width over the tires.
  const [front, rear] = [tyre("front").build(f), tyre("rear").build(f)];
  const outer = (H.tires.value - H.wide.value) / 2;
  const put = (what: THREE.Group, x: number, z: number, turn: number) => {
    const w = what.clone();
    w.position.set(x, AXLE, z);
    w.rotation.set(0, z > 0 ? 0 : PI, 0);
    w.children.forEach((c) => (c.rotation.z = turn));
    truck.add(w);
  };
  for (const s of [1, -1]) {
    put(front, -H.base.value, (s * H.front.value) / 2, 0.3);
    put(rear, 0, s * outer, 0.1);
    put(rear, 0, s * (H.rear.value - outer), 0.22);
  }
  truck.position.set(PARKED[0], PARKED[1], 0);
  return truck;
}

/* ---------- Where it stands ---------- */
/** Block wall: its face toward the hopper, its face toward the reader, and how far each runs. */
const [FACE, NEAR, BLOCK, BACK, LONG] = [-7.56, 4, 1.83, 5, 10] as const;
const FAR = NEAR - BACK * BLOCK;
export const WALL = FACE;
/** The fill behind the wall runs back to the pit, and the haul road comes up along it at one in ten. */
const humps = field(47);
export function rise(x: number, z: number): number {
  const top = PAD - clamp((-x - 42) * 0.1, 0, PAD);
  const beyond = (east: number, south: number) => Math.hypot(Math.max(0, x - east), Math.max(0, z - south));
  const off = Math.min(beyond(FACE - 10.4, FAR - 0.8), beyond(FACE - LONG * BLOCK - 1.2, NEAR));
  const high = top - off * Math.tan(REPOSE * 0.97);
  // Dumped rock lies in humps and gullies; what is driven on is graded flat.
  const rough = off > 0.8 && high > 0.4 ? (humps.fbm(x * 0.42 + 70, z * 0.42 + 70, 4) - 0.5) * 1.5 : 0;
  return Math.max(0, high + rough) - (off > 0 ? 0 : 0.03);
}
/** Rock lying on the fill, thicker toward its foot, where the big ones roll to. */
export function rubble(bake: Bakery, count: number): THREE.Group {
  return scatter(bake, count, 12, (r) => {
    for (let k = 0; k < 40; k++) {
      const south = r() < 0.72;
      const [x, z] = south ? [FACE - 10.4 + 11.5 * r() ** 0.6, FAR - 1.2 - 24 * r()] : [FACE - LONG * BLOCK - 1 + 11 * r() ** 0.7, NEAR + 11 * r() - 1];
      const y = rise(x, z);
      if (y > PAD - 0.5 || (x > FACE - LONG * BLOCK - 1 && z > FAR && z < NEAR)) continue;
      return { x, y, z, size: 0.1 + r() ** 3 * (y < 1.6 ? 0.95 : 0.5) };
    }
    return { x: FACE - 30, y: -2, z: NEAR + 20, size: 0.1 };
  });
}
export function pad(bake: Bakery): THREE.Group {
  const group = new THREE.Group();
  const stone = clad(bake.get("concrete"), { tiles: 0.4, dust: 0.5, fixed: false });
  const [one, c] = [new THREE.Vector3(1, 1, 1), new THREE.Color()];
  const [quarter, flat] = [new THREE.Quaternion().setFromAxisAngle(new THREE.Vector3(0, 1, 0), PI / 2), new THREE.Quaternion()];
  // Precast blocks 6 by 2 by 2 ft in running bond; every other course ends in halves.
  const [whole, half]: [THREE.Matrix4[], THREE.Matrix4[]] = [[], []];
  const lay = (count: number, place: (along: number) => [number, number], turn: THREE.Quaternion) => {
    for (let k = 0; k < COURSES; k++) {
      const [y, odd] = [(k + 0.5) * 0.61, k % 2 === 1];
      for (let i = 0; i < count + (odd ? 1 : 0); i++) {
        const cut = odd && (i === 0 || i === count);
        const along = odd ? (cut ? (i ? count - 0.25 : 0.25) : i) : i + 0.5;
        const [x, z] = place(along * BLOCK);
        (cut ? half : whole).push(new THREE.Matrix4().compose(new THREE.Vector3(x, y, z), turn, one));
      }
    }
  };
  lay(BACK, (a) => [FACE - 0.305, NEAR - a], quarter);
  lay(LONG, (a) => [FACE - 0.62 - a, NEAR - 0.305], flat);
  for (const [list, long] of [[whole, BLOCK], [half, BLOCK / 2]] as const) {
    const mesh = new THREE.InstancedMesh(slab(long - 0.012, 0.602, 0.6, 0, 0, 0, 0.022), stone, list.length);
    list.forEach((at, i) => {
      mesh.setMatrixAt(i, at);
      mesh.setColorAt(i, c.setScalar(0.74 + (((i * 0.618) % 1) * 0.3)));
    });
    mesh.castShadow = mesh.receiveShadow = true;
    group.add(mesh);
  }
  // Fill inside the wall, rolled flat on top.
  const [x0, x1, z0, z1] = [FACE - LONG * BLOCK - 0.6, FACE - 0.6, FAR, NEAR - 0.6];
  const fill = new THREE.Mesh(new THREE.BoxGeometry(x1 - x0, PAD, z1 - z0).translate((x0 + x1) / 2, PAD / 2 - 0.005, (z0 + z1) / 2), clad(bake.get("floor"), { tiles: 0.16, color: "#c2b59d" }));
  fill.receiveShadow = true;
  group.add(fill);
  const kit = new Kit<"concrete" | "galv">();
  // The sill that stops the wheels, with a plate over the gap to the hopper.
  kit.add("concrete", slab(0.62, 0.86, 5.2, FACE - 0.32, PAD + 0.43, 0, 0.04));
  kit.add("galv", slab(HOP.from - FACE - 0.1, 0.02, 4.9, (HOP.from + FACE - 0.3) / 2, PAD + 0.87, 0));
  // Guard rails at the edges, their tops as high as the truck's axles, which is what 30 CFR 56.9300 asks for.
  const run = (a: P2, b: P2) => {
    const n = Math.max(1, Math.round(Math.hypot(b[0] - a[0], b[1] - a[1]) / 1.9));
    for (let i = 0; i <= n; i++) kit.add("galv", slab(0.12, AXLE + 0.05, 0.12, a[0] + ((b[0] - a[0]) * i) / n, PAD + AXLE / 2, a[1] + ((b[1] - a[1]) * i) / n, 0.008));
    for (const h of [0.34, AXLE - 0.15]) kit.add("galv", beam([a[0], PAD + h, a[1]], [b[0], PAD + h, b[1]], 0.3, "C"));
  };
  run([FACE - 0.3, NEAR - 0.3], [FACE - LONG * BLOCK, NEAR - 0.3]);
  run([FACE - 0.3, 2.85], [FACE - 0.3, NEAR - 0.3]);
  run([FACE - 0.3, FAR + 0.2], [FACE - 0.3, -2.85]);
  group.add(kit.build({ concrete: stone, galv: clad(bake.get("steel", 512), { color: "#b9bfc2", metalness: 0.55, tiles: 0.7, dust: 0.45 }) }));
  return group;
}
