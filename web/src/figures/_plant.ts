/**
 * The crushing line, modelled part by part from `_plan.ts`. The side toward the reader is cut away
 * and the cut steel is shown in orange, as on a sectioned training model. Nothing here decides how
 * anything moves: `pose` puts every part where the physics says it is.
 */
import * as THREE from "three";
import { breathe } from "./lib";
import { clad, type Bakery } from "./_matter";
import { bar, beam, bolt, bolts, coil, flywheel, gear, grating, hub, join, Kit, motor, pillow, plate, rail, ring, roll, sheave, slab, turned, vbelts, type G } from "./_parts";
import { CHUTES, DECK, DECKS, FEEDER, HOP, HOPPER, HOUSING, JAW, LEAN, LIP, MAIN, PAN, PRODUCTS, SCREEN, TAIL, type Belt, type Slide } from "./_plan";

export type Finish = "body" | "yellow" | "steel" | "bright" | "worn" | "cut" | "rubber" | "galv" | "concrete" | "dark" | "wheel";
export type Finishes = Record<Finish, THREE.Material>;
/** Gear outlines, computed by frankensim: x and y of each point, in metres. */
export interface Outlines {
  timing: ArrayLike<number>;
  pinion: ArrayLike<number>;
  wheel: ArrayLike<number>;
}
/** The head-drive gears of the main belt. */
export const DRIVE = { pinion: 18, wheel: 72, module: 0.008, gap: (0.008 * (18 + 72)) / 2 };
const PRESSURE = Math.PI / 9;

export function finishes(bake: Bakery, small = false): Finishes {
  const s = small ? 512 : 1024;
  return {
    body: clad(bake.get("paint", s), { color: "#2f6580", tiles: 0.7, dust: 0.62, clearcoat: 0.25, clearcoatRoughness: 0.5 }),
    wheel: clad(bake.get("paint", s), { color: "#c9ccc6", tiles: 0.8, dust: 0.4, clearcoat: 0.2, clearcoatRoughness: 0.45 }),
    yellow: clad(bake.get("paint", s), { color: "#e0a016", tiles: 0.9, dust: 0.45 }),
    steel: clad(bake.get("steel", s), { color: "#a7a49c", metalness: 0.75, tiles: 1.1, dust: 0.5 }),
    bright: clad(bake.get("machined", s), { color: "#eceff0", metalness: 1, tiles: 1.6 }),
    worn: clad(bake.get("worn", s), { color: "#d6d1c8", metalness: 0.85, tiles: 0.8, dust: 0.35 }),
    cut: clad(bake.get("paint", s), { color: "#e4572e", tiles: 1.2, roughness: 0.8 }),
    rubber: clad(bake.get("rubber", s), { tiles: 0.7, dust: 0.3, dustColour: "#8f8270" }),
    galv: clad(bake.get("steel", s), { color: "#b9bfc2", metalness: 0.55, tiles: 0.7, dust: 0.45 }),
    concrete: clad(bake.get("concrete", s), { tiles: 0.35, dust: 0.3 }),
    dark: clad(bake.get("steel", s), { color: "#3a3a3a", metalness: 0.5, tiles: 1, dust: 0.35 }),
  };
}

const V3 = THREE.Vector3;
type P2 = readonly [number, number];

/** A manganese jaw plate with upright corrugations; the ridge tips lie on the line from `top` to `foot`. */
function jawPlate(top: P2, foot: P2, into: 1 | -1, half: number, thick: number, shifted: boolean): G {
  const along = new V3(foot[0] - top[0], foot[1] - top[1], 0);
  const long = along.length();
  along.normalize();
  const n = new V3(-along.y * into, along.x * into, 0);
  const pitch = (half * 2) / 11;
  const s = new THREE.Shape();
  s.moveTo(-half, -thick);
  s.lineTo(half, -thick);
  for (let i = 88; i >= 0; i--) {
    const z = -half + (i / 88) * half * 2;
    const phase = ((z + half) / pitch + (shifted ? 0.5 : 0)) * Math.PI * 2;
    s.lineTo(z, -0.018 + 0.018 * Math.max(-1, Math.min(1, 1.5 * Math.cos(phase))));
  }
  s.closePath();
  const g = new THREE.ExtrudeGeometry(s, { depth: long, bevelEnabled: false });
  // Axes: across the width, out of the face, and along it whichever way keeps the axes right-handed.
  const across = new V3(0, 0, 1);
  const w = new V3().crossVectors(across, n);
  const from = w.dot(along) > 0 ? top : foot;
  return g.applyMatrix4(new THREE.Matrix4().makeBasis(across, n, w).setPosition(from[0], from[1], 0));
}
const slide = (s: Slide, lift = 0): G => {
  const g = slab(s.half[0] * 2, s.half[1] * 2, s.half[2] * 2, 0, lift, 0, 0.003);
  if (s.tilt) g.rotateZ(s.tilt);
  if (s.roll) g.rotateX(s.roll);
  return g.translate(...s.at);
};
const mesh = (g: G, m: THREE.Material) => {
  const out = new THREE.Mesh(g, m);
  out.castShadow = out.receiveShadow = true;
  return out;
};

/* ---------- Jaw crusher ---------- */
async function crusher(f: Finishes) {
  const group = new THREE.Group();
  group.position.set(...JAW.shaft);
  const { half, liner, foot, seat, flywheel: fw } = JAW;
  const wall = 0.07;
  const far = -half - wall / 2 - 0.02;
  const kit = new Kit<Finish>();

  // Far side plate with its ribs and the liner bolts; the near one only where it carries the bearing.
  const outline: P2[] = [[-1.72, -1.7], [-0.62, -1.98], [1.12, -2.28], [1.18, -0.35], [0.62, 0.3], [0.34, 0.12], [-0.34, 0.12], [-0.42, 0.62], [-1.72, 0.62]];
  kit.add("body", plate(outline, wall, far, [[0, 0, 0.19]]));
  for (const x of [-1.45, -0.85, 0.72]) kit.add("body", slab(0.05, 1.75, 0.12, x, -0.75, far - 0.09));
  kit.add("body", slab(2.7, 0.05, 0.12, -0.3, -1.1, far - 0.09), slab(1.2, 0.05, 0.14, -1.1, 0.6, far - 0.09));
  const near: P2[] = [[0.34, 0.12], [0.62, 0.3], [1.18, -0.35], [1.18, -1.32], [0.82, -1.32], [0.44, -0.5], [-0.34, -0.42], [-0.34, 0.12]];
  kit.add("body", plate(near, wall - 0.006, -far - 0.003, [[0, 0, 0.19]]));
  kit.add("cut", plate([[0.44, -0.5], [0.82, -1.32], [0.85, -1.32], [0.47, -0.52]], wall + 0.004, -far), plate([[-0.34, -0.42], [0.44, -0.5], [0.44, -0.53], [-0.34, -0.45]], wall + 0.004, -far), slab(0.36, 0.03, wall + 0.004, 1.0, -1.32, -far));

  // Fixed end: an inclined casting with ribs, sectioned at the reader's side.
  const [ft, fb] = JAW.fixed;
  const lean = Math.atan2(fb[1] - ft[1], fb[0] - ft[0]);
  const back = (d: number): [P2, P2] => {
    const n = [Math.sin(lean), -Math.cos(lean)] as const;
    return [[ft[0] + n[0] * d, ft[1] + n[1] * d], [fb[0] + n[0] * d, fb[1] + n[1] * d]];
  };
  const [bt, bb] = back(liner + 0.004);
  const [ct, cb] = back(liner + 0.17);
  kit.add("body", plate([bt, bb, cb, ct], half * 2 + 0.02, 0));
  for (const z of [-0.52, -0.26, 0, 0.26, 0.52]) kit.add("body", plate([ct, cb, [cb[0] - 0.26, cb[1] + 0.02], [-1.7, -1.3], [-1.7, 0.42], [ct[0] - 0.08, ct[1]]], 0.045, z));
  kit.add("cut", plate([bt, bb, cb, ct], 0.012, half + 0.016));
  kit.add("body", slab(0.06, 2.3, half * 2 + 0.2, -1.74, -0.55, 0), slab(0.4, 0.07, half * 2 + 0.2, -1.55, 0.42, 0));
  kit.add("worn", jawPlate(ft, fb, 1, half - 0.01, liner, false));
  // Wedges that hold the plate, top and bottom, with their bolts.
  kit.add("steel", slab(0.09, 0.12, half * 1.9, ft[0] - 0.02, ft[1] + 0.07, 0), slab(0.09, 0.08, half * 1.9, fb[0] - 0.04, fb[1] - 0.05, 0));
  for (const z of [-0.4, 0, 0.4]) kit.add("steel", bolt(0.036).rotateY(-Math.PI / 2).translate(-1.77, -0.2, z), bolt(0.036).rotateY(-Math.PI / 2).translate(-1.77, -0.9, z));
  // Cheek plates on the far wall, bolted through.
  const cheek: P2[] = [[ft[0] + 0.03, ft[1] - 0.02], [-0.46, 0.3], [-0.36, -1.58], [fb[0] + 0.02, fb[1] + 0.02]];
  kit.add("worn", plate(cheek, 0.02, far + wall / 2 + 0.011));
  kit.add("steel", ...bolts(0.03, [[-0.95, 0.12], [-0.6, 0.12], [-0.8, -0.35], [-0.5, -0.35], [-0.6, -0.85], [-0.45, -1.2]], far + wall / 2 + 0.018));

  // Rear wall, toggle seat with its shims, and the rod that keeps the toggle seated.
  kit.add("body", slab(0.08, 1.95, half * 2 + 0.2, 1.14, -1.3, 0), slab(0.36, 0.34, half * 1.9, 0.98, -1.93, 0), slab(0.5, 0.06, half * 2, 0.9, -2.14, 0));
  kit.add("cut", slab(0.08, 1.95, 0.012, 1.14, -1.3, half + 0.105), slab(0.36, 0.34, 0.012, 0.98, -1.93, half * 0.95 + 0.004));
  const [dx, dy] = [seat[0] - foot[0] - JAW.throw, seat[1] - foot[1]];
  const reach = Math.hypot(dx, dy);
  const aim = Math.atan2(dy, dx);
  const socket = (r: number) => {
    const s = new THREE.Shape().absarc(0, 0, r * 1.02, Math.PI / 2, -Math.PI / 2, false).lineTo(r * 2.3, -r).lineTo(r * 2.3, r).closePath();
    return new THREE.ExtrudeGeometry(s, { depth: half * 1.8, bevelEnabled: false, curveSegments: 20 }).translate(0, 0, -half * 0.9);
  };
  kit.add("steel", (socket(0.05).rotateZ(aim) as G).translate(seat[0], seat[1], 0));
  for (let i = 0; i < 4; i++) kit.add("bright", slab(0.012, 0.3, half * 1.7, 1.085 + i * 0.0, -1.93 + i * 0.0, 0.0));

  // Feet and the bolts that hold them down.
  kit.add("body", slab(0.7, 0.07, half * 2 + 0.5, -1.4, -1.98, 0), ...[-0.74, 0.74].map((z) => slab(0.7, 0.07, 0.3, 0.85, -2.3, z)));
  for (const [x, y] of [[-1.62, -1.945], [-1.18, -1.945], [0.62, -2.265], [1.08, -2.265]] as const) for (const z of [-0.78, 0.78]) kit.add("steel", bolt(0.045).rotateX(-Math.PI / 2).translate(x, y, z));
  // Main bearings on the side plates.
  for (const s of [-1, 1]) kit.add("body", pillow(0.13, 0.2).translate(0, 0, s * 0.77));

  await breathe();
  // Stand: four columns, sills and braces down to the footings.
  const floor = -JAW.shaft[1];
  for (const z of [-0.72, 0.72]) {
    for (const [x, y] of [[-1.55, -2.02], [0.95, -2.34]] as const) {
      kit.add("galv", beam([x, floor + 0.3, z], [x, y, z], 0.26));
      kit.add("concrete", slab(0.7, 0.6, 0.7, x, floor + 0.05, z, 0.03));
      kit.add("steel", slab(0.42, 0.03, 0.42, x, floor + 0.36, z));
      for (const a of [-0.15, 0.15]) for (const b of [-0.15, 0.15]) kit.add("steel", bolt(0.03).rotateX(-Math.PI / 2).translate(x + a, floor + 0.375, z + b));
    }
    kit.add("galv", beam([-1.55, -2.16, z], [0.95, -2.42, z], 0.24));
  }
  kit.add("galv", beam([-1.55, floor + 0.5, -0.72], [0.95, -2.5, -0.72], 0.12, "L"), beam([-1.55, -2.3, -0.72], [0.95, floor + 0.5, -0.72], 0.12, "L"));

  await breathe();
  // Motor on its rails behind the machine.
  const [mx, my] = JAW.motor.at;
  kit.add("body", motor(0.29, 1.0).translate(mx, my, -fw.z - 0.72));
  kit.add("galv", beam([mx - 0.4, my - 0.44, -fw.z - 1.1], [mx - 0.4, my - 0.44, -fw.z - 0.3], 0.14, "C"), beam([mx + 0.4, my - 0.44, -fw.z - 1.1], [mx + 0.4, my - 0.44, -fw.z - 0.3], 0.14, "C"));
  for (const x of [mx - 0.42, mx + 0.42]) for (const z of [-fw.z - 1.05, -fw.z - 0.35]) kit.add("galv", beam([x, floor, z], [x, my - 0.52, z], 0.14));
  kit.add("rubber", vbelts([0, 0], fw.r - 0.006, [mx, my], JAW.motor.r - 0.004, 6, 0.037, -fw.z));
  group.add(kit.build(f));

  await breathe();
  // Shaft: turns with the flywheels, its eccentric lobes and the inner races.
  const shaft = new THREE.Group();
  const turning = new Kit<Finish>();
  turning.add("bright", bar(0.13, 2.36, 0, 0, -0.17, 40), bar(0.178, 1.02, JAW.throw, 0, 0, 48), turned([[0.13, -0.05], [0.16, -0.05], [0.16, 0.05], [0.13, 0.05]]).translate(0, 0, 0.56), slab(0.05, 0.03, 0.34, 0, 0.133, 0.84));
  turning.add("cut", bar(0.128, 0.012, 0, 0, 1.016, 40));
  turning.add("wheel", flywheel(fw.r, fw.wide, 0.13, 6, true).rotateZ(Math.PI).translate(0, 0, -fw.z));
  turning.add("steel", turned([[0, 0], [0.12, 0], [0.12, 0.02], [0, 0.02]]).translate(0, 0, -1.37), ...bolts(0.02, ring(0.08, 3), -1.37, -1));
  shaft.add(turning.build(f));
  group.add(shaft);
  const small = new THREE.Group();
  small.position.set(mx, my, -fw.z);
  small.add(mesh(sheave(JAW.motor.r, 6, 0.045, 0.037), f.steel));
  group.add(small);

  await breathe();
  // Pitman: a cast beam hung on the eccentric through two rows of rollers.
  const pitman = new THREE.Group();
  const [mt, mb] = JAW.moving;
  const face = (d: number) => [mt[0] - JAW.throw + d, mb[0] - JAW.throw + d] as const;
  const [x0, x1] = face(liner + 0.004);
  const body: P2[] = [[x0, mt[1]], [x1, mb[1] - 0.02], [x1 + 0.2, mb[1] - 0.1], [0.05, -1.72], [foot[0] + 0.02, foot[1] - 0.14], [foot[0] + 0.03, foot[1] + 0.12], [0.02, -1.2], [0.1, -0.72], [0.31, -0.24]];
  for (let i = 0; i <= 16; i++) {
    const a = -0.65 + (i / 16) * 2.95;
    body.push([0.37 * Math.cos(a), 0.37 * Math.sin(a)]);
  }
  const cast = new Kit<Finish>();
  cast.add("body", plate(body, half * 2 - 0.09, 0, [[0, 0, 0.268]], 0.012));
  for (const z of [-0.42, -0.14, 0.14, 0.42]) cast.add("body", plate([[0.24, -0.3], [0.05, -1.15], [0.13, -1.3], [0.36, -0.36]], 0.04, z));
  cast.add("worn", jawPlate([mt[0] - JAW.throw, mt[1]], [mb[0] - JAW.throw, mb[1]], -1, half - 0.03, liner, true));
  cast.add("steel", slab(0.12, 0.13, half * 1.8, x0 - 0.02, mt[1] + 0.075, 0));
  for (const z of [-0.36, 0, 0.36]) cast.add("steel", bolt(0.04).rotateX(-Math.PI / 2).translate(x0 - 0.02, mt[1] + 0.14, z));
  cast.add("bright", turned([[0.248, -0.52], [0.268, -0.52], [0.268, 0.52], [0.248, 0.52], [0.248, -0.52]], 64));
  cast.add("steel", (socket(0.05).rotateZ(aim + Math.PI) as G).translate(foot[0], foot[1], 0), ...bolts(0.022, ring(0.31, 10, 0, 0, 0.2).filter(([x, y]) => y > -0.12 || x > 0), half - 0.045));
  // Eye for the tension rod.
  cast.add("steel", slab(0.12, 0.1, 0.12, 0.1, -1.72, 0.3));
  pitman.add(cast.build(f));
  group.add(pitman);
  await breathe();
  const COUNT = 17;
  const [inner, mid] = [0.18, 0.214];
  const rollers = new THREE.InstancedMesh(bar(0.0335, 0.2, 0, 0, 0, 14), f.bright, COUNT * 2);
  rollers.castShadow = true;
  const cage = mesh(join([-0.42, 0.42].map((z) => plate(ring(mid + 0.014, 48), 0.02, z, [[0, 0, mid - 0.014]]))), f.dark);
  pitman.add(rollers, cage);

  // Toggle plate: a flat with rounded ends that roll in their seats.
  const toggle = mesh(
    join([slab(reach - 0.05, 0.075, half * 1.72, 0, 0, 0, 0.02), bar(0.048, half * 1.72, -reach / 2, 0, 0, 24), bar(0.048, half * 1.72, reach / 2, 0, 0, 24)]),
    f.steel,
  );
  const rod = mesh(join([bar(0.024, 1.62, 0, 0, 0.81, 16), ...[1.5, 1.46].map((z) => bolt(0.045, 0, 0, z))]), f.bright);
  const spring = mesh(coil(0.02, 0.12, 6, 0.3).rotateX(Math.PI / 2), f.yellow);
  const cup = mesh(bar(0.085, 0.02), f.steel);
  group.add(toggle, rod, spring, cup);

  const dummy = new THREE.Object3D();
  const p = new V3();
  const q = new V3();
  return {
    group,
    /** `angle` and `lean` are the shaft's and the pitman's turns; `gap` moves the discharge setting. */
    pose(angle: number, lean: number) {
      shaft.rotation.z = angle;
      small.rotation.z = (angle * fw.r) / JAW.motor.r;
      pitman.position.set(JAW.throw * Math.cos(angle), JAW.throw * Math.sin(angle), 0);
      pitman.rotation.z = lean;
      // Rollers go round at the mean of the two races and spin between them.
      const orbit = (inner * angle + 0.248 * lean) / (inner + 0.248);
      const own = orbit - ((angle - orbit) * inner) / 0.0335;
      for (let i = 0; i < COUNT * 2; i++) {
        const a = orbit - lean + ((i % COUNT) / COUNT) * Math.PI * 2 + (i < COUNT ? 0 : Math.PI / COUNT);
        dummy.position.set(mid * Math.cos(a), mid * Math.sin(a), i < COUNT ? 0.41 : -0.41);
        dummy.rotation.z = own - lean;
        dummy.updateMatrix();
        rollers.setMatrixAt(i, dummy.matrix);
      }
      rollers.instanceMatrix.needsUpdate = true;
      cage.rotation.z = orbit - lean;
      const [c, s] = [Math.cos(lean), Math.sin(lean)];
      p.set(pitman.position.x + foot[0] * c - foot[1] * s, pitman.position.y + foot[0] * s + foot[1] * c, 0);
      toggle.position.set((p.x + seat[0]) / 2, (p.y + seat[1]) / 2, 0);
      toggle.rotation.z = Math.atan2(seat[1] - p.y, seat[0] - p.x);
      // The rod runs from the pitman's eye through the rear wall; the spring takes up the change.
      q.set(pitman.position.x + 0.1 * c + 1.72 * s, pitman.position.y + 0.1 * s - 1.72 * c, 0.3);
      const out = new V3(1.18, -2.12, 0.3);
      rod.position.copy(q);
      rod.lookAt(group.localToWorld(out.clone()));
      const way = out.clone().sub(q);
      const run = way.length();
      way.normalize();
      spring.position.copy(out);
      spring.quaternion.copy(rod.quaternion);
      spring.scale.z = (1.44 - run) / 0.3;
      cup.position.copy(q).addScaledVector(way, 1.44);
      cup.quaternion.copy(rod.quaternion);
    },
  };
}

/* ---------- Shaken machines ---------- */
type Shaken = typeof FEEDER | typeof SCREEN;
type Geared = typeof FEEDER;
/** Two unbalanced shafts with their timing gears, as they sit in the box. `z` is the gears' plane. */
function exciter(f: Finishes, m: Geared, outline: ArrayLike<number>, from: number, to: number, z: number) {
  const group = new THREE.Group();
  const { teeth, module, face } = m.gears;
  const root = module * (teeth / 2 - 1.25);
  const stroke = m.stroke;
  const toward = stroke - Math.PI / 2;
  const long = to - from;
  const shafts = m.shafts.map(([x, y], i) => {
    const g = new THREE.Group();
    g.position.set(x, y, 0);
    const kit = new Kit<Finish>();
    kit.add("bright", bar(0.045, long + 0.36, 0, 0, (from + to) / 2 + (i ? 0.06 : -0.06), 28));
    // One tooth of the first gear points at the second shaft, one gap of the second at the first.
    kit.add("bright", gear(outline, face, root, 0.045).rotateZ(i ? toward + Math.PI + Math.PI / teeth : toward).translate(0, 0, z));
    // Half-round weights, set apart along the shafts so they pass each other.
    const r = Math.min(0.17, (Math.hypot(m.shafts[1][0] - m.shafts[0][0], m.shafts[1][1] - m.shafts[0][1]) - 0.055) * 0.95);
    const half = new THREE.Shape().absarc(0, 0, r, stroke - 1.45, stroke + 1.45, false).absarc(0, 0, 0.075, stroke + 1.45, stroke - 1.45 + Math.PI * 2, false).closePath();
    for (const k of [0, 1]) {
      const at = from + long * (0.14 + k * 0.5 + (i ? 0.22 : 0));
      const w = new THREE.ExtrudeGeometry(half, { depth: long * 0.17, bevelEnabled: true, bevelSize: 0.004, bevelThickness: 0.004, bevelSegments: 1, curveSegments: 24 });
      kit.add("dark", (w as G).translate(0, 0, at - long * 0.085));
      kit.add("steel", ...bolts(0.018, [[Math.cos(stroke) * 0.11 - Math.sin(stroke) * 0.05, Math.sin(stroke) * 0.11 + Math.cos(stroke) * 0.05], [Math.cos(stroke) * 0.11 + Math.sin(stroke) * 0.05, Math.sin(stroke) * 0.11 - Math.cos(stroke) * 0.05]], at + long * 0.09));
    }
    g.add(kit.build(f));
    group.add(g);
    return g;
  });
  return {
    group,
    pose(a: number, b: number) {
      shafts[0]!.rotation.z = a;
      shafts[1]!.rotation.z = b;
    },
  };
}
/** Coil springs under the four corners, standing on seats that do not move. */
/** One shaft across the box in its housing, with a weighted flywheel outside each side plate. It turns about its own middle. */
function eccentric(f: Finishes, wide: number) {
  const still = new Kit<Finish>();
  const { r } = HOUSING;
  still.add("body", bar(r, wide * 2 - 0.02, 0, 0, 0, 36));
  for (const s of [-1, 1]) {
    // Flanged bearing housings, bolted through the side plates.
    still.add("body", bar(0.2, 0.05, 0, 0, s * (wide + 0.065), 40), bar(0.15, 0.09, 0, 0, s * (wide + 0.1), 40));
    still.add("steel", ...bolts(0.018, ring(0.175, 8, 0, 0), s * (wide + 0.09), s));
  }
  const turn = new Kit<Finish>();
  turn.add("bright", bar(0.045, wide * 2 + 0.62, 0, 0, 0, 28));
  for (const s of [-1, 1]) {
    const z = s * (wide + 0.215);
    const rim = new THREE.Shape().absarc(0, 0, 0.27, 0, Math.PI * 2, false);
    // Four lightening holes; the weight is bolted over the side that has none.
    for (const a of [Math.PI * 0.62, Math.PI, Math.PI * 1.38]) rim.holes.push(new THREE.Path().absarc(Math.cos(a) * 0.165, Math.sin(a) * 0.165, 0.055, 0, Math.PI * 2, true));
    turn.add("dark", (new THREE.ExtrudeGeometry(rim, { depth: 0.05, bevelEnabled: true, bevelSize: 0.004, bevelThickness: 0.004, bevelSegments: 1, curveSegments: 40 }) as G).translate(0, 0, z - 0.025));
    turn.add("steel", bar(0.075, 0.09, 0, 0, z, 28));
    const lump = new THREE.Shape().absarc(0, 0, 0.255, -1.05, 1.05, false).absarc(0, 0, 0.095, 1.05, -1.05, true).closePath();
    turn.add("yellow", (new THREE.ExtrudeGeometry(lump, { depth: 0.05, bevelEnabled: true, bevelSize: 0.004, bevelThickness: 0.004, bevelSegments: 1, curveSegments: 28 }) as G).translate(0, 0, s > 0 ? z + 0.03 : z - 0.08));
    turn.add("steel", ...bolts(0.02, [[0.19, -0.12], [0.215, 0], [0.19, 0.12]], z + s * 0.085, s));
  }
  const shaft = turn.build(f);
  const group = new THREE.Group();
  group.add(still.build(f), shaft);
  group.position.set(SCREEN.shafts[0]![0], SCREEN.shafts[0]![1], 0);
  return { group, pose(a: number) { shaft.rotation.z = a; } };
}

function mounts(f: Finishes, m: Shaken, wide: number, still: THREE.Group) {
  const { wire, mean, turns, height } = m.spring;
  const one = coil(wire, mean, turns, height);
  const springs: { mesh: THREE.Mesh; x: number }[] = [];
  const kit = new Kit<Finish>();
  for (const x of [-m.half, m.half]) {
    for (const z of [-wide, wide]) {
      for (const d of [-0.115, 0.115]) {
        const s = mesh(one, f.yellow);
        s.position.set(m.rest[0] + x + d, m.rest[1] - m.drop - height, z);
        still.add(s);
        springs.push({ mesh: s, x: x + d });
      }
      kit.add("steel", slab(0.5, 0.03, 0.24, m.rest[0] + x, m.rest[1] - m.drop - height - 0.015, z));
      kit.add("galv", beam([m.rest[0] + x - 0.27, m.rest[1] - m.drop - height - 0.12, z], [m.rest[0] + x + 0.27, m.rest[1] - m.drop - height - 0.12, z], 0.18));
    }
  }
  still.add(kit.build(f));
  return (dx: number, dy: number, tilt: number) => {
    for (const { mesh: s, x } of springs) {
      const up = dy + x * tilt;
      s.scale.y = (height + up) / height;
      // The foot stays put and the head goes along: a small lean.
      s.rotation.z = -(dx + m.drop * tilt) / height;
    }
  };
}

async function feeder(f: Finishes, o: Outlines) {
  const group = new THREE.Group();
  const box = new THREE.Group();
  box.position.set(...FEEDER.rest);
  const kit = new Kit<Finish>();
  const [long, w] = [PAN.half[0] * 2, PAN.half[2]];
  const pan = new Kit<Finish>();
  pan.add("worn", slab(long, 0.03, w * 2, 0, 0.015, 0));
  pan.add("body", slab(long, 0.02, w * 2 + 0.06, 0, -0.012, 0), slab(long, 0.62, 0.025, 0, 0.29, -w - 0.02), slab(long, 0.16, 0.025, 0, 0.06, w + 0.02));
  pan.add("cut", slab(long, 0.012, 0.03, 0, 0.144, w + 0.02));
  pan.add("body", slab(long, 0.05, 0.09, 0, 0.6, -w - 0.05), slab(0.03, 0.62, w * 2, -long / 2, 0.29, 0));
  for (let x = -long / 2 + 0.2; x < long / 2; x += 0.42) pan.add("body", slab(0.05, 0.6, 0.07, x, 0.28, -w - 0.065), beam([x, -0.12, -w - 0.05], [x, -0.12, w + 0.05], 0.18));
  pan.add("body", slab(long, 0.03, 0.26, 0, -0.22, -w + 0.15), slab(long, 0.03, 0.26, 0, -0.22, w - 0.15));
  const deck = pan.build(f);
  deck.rotation.z = PAN.tilt;
  deck.position.set(PAN.at[0], PAN.at[1], 0);
  box.add(deck);
  await breathe();
  // Exciter case, open toward the reader.
  const mid = [(FEEDER.shafts[0][0] + FEEDER.shafts[1][0]) / 2, (FEEDER.shafts[0][1] + FEEDER.shafts[1][1]) / 2] as const;
  const turn = FEEDER.stroke;
  const case1 = (g: G) => g.rotateZ(turn).translate(mid[0], mid[1], 0);
  kit.add("body", case1(slab(0.03, 0.66, 1.0, -0.2, 0, -0.04)), case1(slab(0.03, 0.66, 1.0, 0.2, 0, -0.04)), case1(slab(0.43, 0.03, 1.0, 0, 0.32, -0.04)), case1(slab(0.43, 0.03, 1.0, 0, -0.32, -0.04)), case1(slab(0.4, 0.64, 0.03, 0, 0, -0.53)));
  kit.add("cut", case1(slab(0.034, 0.66, 0.01, -0.2, 0, 0.465)), case1(slab(0.034, 0.66, 0.01, 0.2, 0, 0.465)), case1(slab(0.43, 0.034, 0.01, 0, 0.32, 0.465)), case1(slab(0.43, 0.034, 0.01, 0, -0.32, 0.465)));
  for (const x of [-0.3, 0.3]) kit.add("body", beam([mid[0] + x, mid[1] + 0.2, -0.45], [mid[0] + x, -0.16, -0.45], 0.16), beam([mid[0] + x, mid[1] + 0.2, 0.3], [mid[0] + x, -0.16, 0.3], 0.16));
  // Brackets over the springs.
  for (const x of [-FEEDER.half, FEEDER.half]) for (const z of [-0.74, 0.74]) kit.add("body", slab(0.5, 0.03, 0.34, x, -FEEDER.drop + 0.015, z * 0.945), slab(0.03, 0.18, 0.2, x - 0.14, -FEEDER.drop + 0.1, z), slab(0.03, 0.18, 0.2, x + 0.14, -FEEDER.drop + 0.1, z));
  box.add(kit.build(f));
  await breathe();
  const drive = exciter(f, FEEDER, o.timing, -0.5, 0.34, 0.4);
  box.add(drive.group);
  group.add(box);
  const still = new THREE.Group();
  const seats = mounts(f, FEEDER, 0.74, still);
  await breathe();
  const base = FEEDER.rest[1] - FEEDER.drop - FEEDER.spring.height - 0.21;
  const frame = new Kit<Finish>();
  for (const z of [-0.74, 0.74]) {
    frame.add("galv", beam([-6.3, base - 0.13, z], [-1.75, base - 0.13, z], 0.26));
    for (const x of [-6.1, -5.3, -2.2]) frame.add("galv", beam([x, 0, z], [x, base - 0.26, z], 0.24)), frame.add("concrete", slab(0.6, 0.4, 0.6, x, 0.05, z, 0.03));
  }
  frame.add("galv", beam([-6.1, 0.3, -0.74], [-2.2, base - 0.4, -0.74], 0.12, "L"), beam([-6.1, base - 0.4, -0.74], [-2.2, 0.3, -0.74], 0.12, "L"));
  // Hopper: worn plate inside ribbed plate. The wing toward the reader is see-through, with its frame left in place.
  const wing = HOP.neck + HOP.top - HOP.bend;
  const across = (y: number) => HOP.neck + Math.max(0, y - HOP.bend);
  const back = HOPPER[0]!;
  const lean = new THREE.Matrix4().makeRotationZ(back.tilt).setPosition(...back.at).multiply(new THREE.Matrix4().makeRotationX(-Math.PI / 2));
  // Along the plate from its top, past the bend in the wings, to its foot: as wide as they leave it.
  const edge = [-back.half[0], (HOP.bend - back.at[1]) / Math.sin(back.tilt), back.half[0]].map((u) => [u, across(back.at[1] + u * Math.sin(back.tilt))] as const);
  const outline = [...edge, ...edge.map(([u, w]) => [u, -w] as const).reverse()];
  frame.add("worn", plate(outline, 0.02, 0.01).applyMatrix4(lean));
  frame.add("body", plate(outline, 0.02, -0.012).applyMatrix4(lean));
  const [far, front] = [HOPPER[3]!, HOPPER[5]!];
  frame.add("worn", slide(HOPPER[1]!), slide(far));
  frame.add("body", slide({ ...far, at: [far.at[0], far.at[1] - 0.028, far.at[2] - 0.028] }), slide({ ...HOPPER[1]!, at: [HOPPER[1]!.at[0], HOPPER[1]!.at[1], HOPPER[1]!.at[2] - 0.04] }));
  const face: P2[] = [[-HOP.neck, HOP.bend], [-HOP.neck, HOP.gate], [HOP.neck, HOP.gate], [HOP.neck, HOP.bend], [wing, HOP.top], [-wing, HOP.top]];
  frame.add("body", plate(face, 0.03, 0, [], 0.003).rotateY(-Math.PI / 2).translate(front.at[0] + 0.02, 0, 0));
  for (const y of [HOP.gate + 0.06, 8.25]) frame.add("body", beam([HOP.to + 0.09, y, -across(y) + 0.1], [HOP.to + 0.09, y, across(y) - 0.1], 0.14));
  for (let x = HOP.from + 0.3; x <= HOP.to; x += 0.61) frame.add("body", beam([x, HOP.bend - 0.02, -HOP.neck - 0.1], [x, HOP.top - 0.04, -wing - 0.06], 0.12));
  for (const z of [-1, 1]) {
    frame.add("body", beam([HOP.from, HOP.top, z * wing], [HOP.to + 0.08, HOP.top, z * wing], 0.14, "box"));
    frame.add(z > 0 ? "cut" : "body", beam([HOP.from + 0.02, HOP.bend, z * HOP.neck], [HOP.from + 0.02, HOP.top, z * wing], 0.09, "box"), beam([HOP.to, HOP.bend, z * HOP.neck], [HOP.to, HOP.top, z * wing], 0.09, "box"));
    // Legs beside the feeder's frame carry it, with a brace in each side.
    for (const x of [HOP.from + 0.25, HOP.to - 0.2]) frame.add("galv", beam([x, 0, z * (wing - 0.3)], [x, HOP.top - 0.36, z * (wing - 0.3)], 0.2)), frame.add("concrete", slab(0.6, 0.4, 0.6, x, 0.05, z * (wing - 0.3), 0.03));
    if (z < 0) frame.add("galv", beam([HOP.from + 0.25, 0.4, z * (wing - 0.3)], [HOP.to - 0.2, 5.6, z * (wing - 0.3)], 0.12, "L"));
  }
  const pane = new THREE.Mesh(slide(HOPPER[4]!), new THREE.MeshPhysicalMaterial({ color: "#a9cbd9", transparent: true, opacity: 0.16, roughness: 0.15, depthWrite: false, side: THREE.DoubleSide }));
  still.add(pane);
  still.add(frame.build(f));
  group.add(still);
  return {
    group,
    pose([dx, dy, tilt, a, b]: readonly number[]) {
      box.position.set(FEEDER.rest[0] + dx!, FEEDER.rest[1] + dy!, 0);
      box.rotation.z = tilt!;
      drive.pose(a!, b!);
      seats(dx!, dy!, tilt!);
    },
  };
}

/** Woven wire: every wire goes over one neighbour and under the next. */
function cloth({ open, slot, wire }: (typeof DECKS)[number], long: number, wide: number): G {
  const [px, pz] = [slot + wire, open + wire];
  const [nx, nz] = [Math.floor(long / px), Math.floor(wide / pz)];
  const at: number[] = [];
  const strand = (count: number, place: (k: number) => [number, number, number]) => {
    const pts: number[][] = [];
    for (let k = 0; k <= count; k++) pts.push(place(k));
    const SIDES = 6;
    const circle = (k: number) => {
      const [a, b] = [pts[Math.max(0, k - 1)]!, pts[Math.min(count, k + 1)]!];
      const d = new V3(b[0]! - a[0]!, b[1]! - a[1]!, b[2]! - a[2]!).normalize();
      const u = new V3(0, 1, 0).addScaledVector(d, -d.y).normalize();
      const v = new V3().crossVectors(d, u);
      return Array.from({ length: SIDES }, (_, s) => {
        const t = (s / SIDES) * Math.PI * 2;
        return pts[k]!.map((c, i) => c + (wire / 2) * (Math.cos(t) * u.getComponent(i) + Math.sin(t) * v.getComponent(i)));
      });
    };
    let last = circle(0);
    for (let k = 1; k <= count; k++) {
      const next = circle(k);
      for (let s = 0; s < SIDES; s++) {
        const t = (s + 1) % SIDES;
        at.push(...last[s]!, ...next[s]!, ...next[t]!, ...last[s]!, ...next[t]!, ...last[t]!);
      }
      last = next;
    }
  };
  const lift = wire * 0.5;
  for (let j = -nz; j <= nz; j++) strand(nx * 2, (k) => [(k - nx) * px, lift * ((k + j) % 2 ? 1 : -1), j * pz]);
  for (let i = -nx; i <= nx; i++) strand(nz * 2, (k) => [i * px, -lift * ((k + i) % 2 ? 1 : -1), (k - nz) * pz]);
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
  g.computeVertexNormals();
  return g;
}

async function screen(f: Finishes, o: Outlines) {
  const group = new THREE.Group();
  const box = new THREE.Group();
  const { long, wide } = DECK;
  // What lies along the decks, and what is level or stands square to the stroke.
  const kit = new Kit<Finish>();
  const level = new Kit<Finish>();
  const [L, H, B] = [long + 0.12, 1.1, -0.98];
  const outline: P2[] = [[-L, B + 0.12], [-L + 0.12, B], [L - 0.12, B], [L, B + 0.12], [L, 0.8], [L - 0.3, H], [-L + 0.3, H], [-L, 0.8]];
  const zf = -wide - 0.03;
  kit.add("body", plate(outline, 0.02, zf));
  // Near plate: a rim is left, so the decks can be seen.
  const s = new THREE.Shape(outline.map(([x, y]) => new THREE.Vector2(x, y)));
  // Two openings with a web between them, which carries the near bearing.
  const windows: P2[][] = [-1, 1].map((k) => [[k * (L - 0.13), B + 0.2], [k * 0.34, B + 0.2], [k * 0.34, 0.66], [k * (L - 0.13), 0.66]] as P2[]);
  const rim = (window: P2[], d: number) => {
    const [xs, ys] = [window.map((p) => p[0]), window.map((p) => p[1])];
    const [x0, x1, y0, y1] = [Math.min(...xs) - d, Math.max(...xs) + d, Math.min(...ys) - d, Math.max(...ys) + d];
    return [[x0, y0], [x1, y0], [x1, y1], [x0, y1]].map(([x, y]) => new THREE.Vector2(x, y));
  };
  for (const w of windows) s.holes.push(new THREE.Path(rim(w, 0).reverse()));
  kit.add("body", new THREE.ExtrudeGeometry(s, { depth: 0.02, bevelEnabled: false }).translate(0, 0, wide + 0.02) as G);
  for (const w of windows) {
    const edge = new THREE.Shape(rim(w, 0.012));
    edge.holes.push(new THREE.Path(rim(w, 0).reverse()));
    kit.add("cut", new THREE.ExtrudeGeometry(edge, { depth: 0.026, bevelEnabled: false }).translate(0, 0, wide + 0.017) as G);
  }
  // Stiffeners, huck bolts along the cross members, spring brackets.
  for (const x of [-1.95, -1.1, -0.42, 0.42, 1.1, 1.95]) kit.add("body", slab(0.07, 1.55, 0.05, x, -0.12, zf - 0.035));
  for (const z of [-1, 1]) kit.add("body", slab(L * 2 - 0.3, 0.07, 0.05, 0, B + 0.09, z * (wide + 0.055)));
  for (const d of DECKS) {
    await breathe();
    kit.add("worn", cloth(d, long, wide).translate(0, d.y, 0));
    for (let x = -long + 0.25; x <= long; x += 0.6) {
      kit.add("body", bar(0.045, wide * 2, x, d.y - 0.12, 0, 16));
      kit.add("steel", ...bolts(0.016, ring(0.075, 4, x, d.y - 0.12, 0.78), zf - 0.012, -1), ...bolts(0.016, ring(0.075, 4, x, d.y - 0.12, 0.78), wide + 0.042));
    }
    // Tension rails that pull the cloth tight, and the crown bars it bears on.
    for (const z of [-1, 1]) kit.add("steel", beam([-long, d.y + 0.03, z * (wide - 0.035)], [long, d.y + 0.03, z * (wide - 0.035)], 0.07, "L", z > 0 ? Math.PI / 2 : 0));
    for (const z of [-0.36, 0, 0.36]) kit.add("rubber", slab(long * 2, 0.05, 0.02, 0, d.y - d.wire - 0.028, z));
  }
  // The plate that closes the feed end, and the feed lip that reaches back under the belt's head.
  kit.add("body", slab(0.04, TAIL.lip - TAIL.foot, wide * 2, TAIL.x, (TAIL.lip + TAIL.foot) / 2, 0));
  kit.add("worn", slab(LIP.x[1] - LIP.x[0], 0.024, wide * 2 - 0.04, (LIP.x[0] + LIP.x[1]) / 2, LIP.y - 0.012, 0));
  for (const z of [-0.5, 0, 0.5]) kit.add("body", slab(0.1, 0.12, 0.02, TAIL.x - 0.07, LIP.y - 0.085, z));
  for (const x of [-SCREEN.half, SCREEN.half]) for (const z of [-0.95, 0.95]) level.add("body", slab(0.52, 0.03, 0.28, x, -SCREEN.drop + 0.015, z), slab(0.03, 0.44, 0.22, x - 0.17, -SCREEN.drop + 0.24, z - Math.sign(z) * 0.03), slab(0.03, 0.44, 0.22, x + 0.17, -SCREEN.drop + 0.24, z - Math.sign(z) * 0.03));
  await breathe();
  const decks = kit.build(f);
  decks.rotation.z = LEAN;
  box.add(decks, level.build(f));
  await breathe();
  const drive = eccentric(f, wide);
  box.add(drive.group);
  const pulley = mesh(sheave(0.16, 3, 0.045), f.steel);
  pulley.position.set(SCREEN.shafts[0]![0], SCREEN.shafts[0]![1], -wide - 0.36);
  box.add(pulley);
  group.add(box);

  await breathe();
  const still = new THREE.Group();
  const seats = mounts(f, SCREEN, 0.95, still);
  const base = SCREEN.rest[1] - SCREEN.drop - SCREEN.spring.height - 0.21;
  const [cx, floor] = [SCREEN.rest[0], base - 0.15];
  const frame = new Kit<Finish>();
  for (const z of [-0.95, 0.95]) {
    frame.add("galv", beam([cx - 2.6, floor, z], [cx + 2.6, floor, z], 0.3));
    for (const x of [-2.4, 2.4]) {
      frame.add("galv", beam([cx + x, 0.2, z], [cx + x, floor - 0.15, z], 0.26));
      frame.add("concrete", slab(0.7, 0.4, 0.7, cx + x, 0.05, z, 0.03));
      frame.add("steel", slab(0.42, 0.03, 0.42, cx + x, 0.26, z), ...[-0.15, 0.15].flatMap((a) => [-0.15, 0.15].map((b) => bolt(0.028).rotateX(-Math.PI / 2).translate(cx + x + a, 0.275, z + b))));
    }
  }
  // Cross beams: high at the feed end, and low at the other, clear of the chutes.
  for (const [x, y] of [[-2.4, floor], [2.4, 0.72]] as const) frame.add("galv", beam([cx + x, y, -0.95], [cx + x, y, 0.95], 0.24));
  // Knee braces, since a belt runs out between the legs.
  for (const s of [-1, 1]) frame.add("galv", beam([cx + s * 2.4, floor - 0.95, -0.95], [cx + s * 1.6, floor - 0.15, -0.95], 0.12, "L"));
  // Walkway behind the screen, with its handrail and stair.
  const deckY = SCREEN.rest[1] - 0.55;
  frame.add("galv", grating(cx - 2.9, cx + 2.9, -2.15, -1.3, deckY));
  for (const x of [-2.8, 0, 2.45]) frame.add("galv", beam([cx + x, deckY - 0.1, -2.15], [cx + x, deckY - 0.1, -0.95], 0.14, "C"), beam([cx + x, 0, -2.1], [cx + x, deckY - 0.15, -2.1], 0.16));
  frame.add("yellow", rail([[cx - 2.9, deckY, -1.32], [cx - 2.9, deckY, -2.13], [cx + 2.9, deckY, -2.13], [cx + 2.9, deckY, -1.32]]));
  // Motor on a pivoted base, belts to the driven shaft.
  const m = [cx + 0.55 + 1.35, SCREEN.rest[1] + 0.35] as const;
  frame.add("body", motor(0.17, 0.62).translate(m[0], m[1], -wide - 0.36 - 0.46));
  frame.add("galv", beam([m[0], deckY, -1.36], [m[0], m[1] - 0.24, -1.36], 0.16), slab(0.44, 0.03, 0.62, m[0], m[1] - 0.23, -wide - 0.82));
  still.add(frame.build(f));
  const small = mesh(sheave(0.085, 3, 0.022), f.steel);
  small.position.set(m[0], m[1], -wide - 0.36);
  const a = [cx + SCREEN.shafts[0]![0], SCREEN.rest[1] + SCREEN.shafts[0]![1]] as const;
  const belts = mesh(vbelts(a, 0.157, m, 0.083, 3, 0.0255, -wide - 0.36), f.rubber);
  belts.matrixAutoUpdate = false;
  still.add(small, belts);
  group.add(still);
  const gap = [a[0] - m[0], a[1] - m[1]] as const;
  const square = gap[0] ** 2 + gap[1] ** 2;
  return {
    group,
    pose([dx, dy, tilt, one]: readonly number[]) {
      box.position.set(SCREEN.rest[0] + dx!, SCREEN.rest[1] + dy!, 0);
      box.rotation.z = tilt!;
      drive.pose(one!);
      pulley.rotation.z = one!;
      small.rotation.z = (one! * 0.16) / 0.085;
      seats(dx!, dy!, tilt!);
      // The motor end stays, the shaft end goes along: a shear along the belts.
      const [mx, my] = [dx! - SCREEN.shafts[0]![1] * tilt!, dy! + SCREEN.shafts[0]![0] * tilt!];
      const [ux, uy] = [gap[0] / square, gap[1] / square];
      const off = -(m[0] * ux + m[1] * uy);
      belts.matrix.set(1 + mx * ux, mx * uy, 0, mx * off, my * ux, 1 + my * uy, 0, my * off, 0, 0, 1, 0, 0, 0, 0, 1);
    },
  };
}

/* ---------- Belt conveyors ---------- */
export async function conveyor(f: Finishes, b: Belt, o?: Outlines) {
  const group = new THREE.Group();
  const [from, to] = [new V3(...b.from), new V3(...b.to)];
  const long = from.distanceTo(to);
  const along = to.clone().sub(from).normalize();
  // Own axes: x along the belt, y up out of it, z across.
  const across = new V3().crossVectors(along, new V3(0, 1, 0)).normalize();
  const up = new V3().crossVectors(across, along);
  group.matrixAutoUpdate = false;
  group.matrix.makeBasis(along, up, across).setPosition(from);
  const kit = new Kit<Finish>();
  const { flat, wing, trough, pulley: R } = b;
  const wide = flat + wing;
  const thick = 0.012;

  // The belt: troughed between the ends, flat where it meets the pulleys, and back underneath.
  const rubber: number[] = [];
  const section = (x: number): number[][] => {
    const ease = (t: number) => Math.min(1, Math.max(0, t)) ** 0.8;
    const a = trough * ease(Math.min(x / 0.9, (long - x) / 0.9));
    const lift = (1 - ease(Math.min(x / 0.9, (long - x) / 0.9))) * 0.02;
    return [[-flat - wing * Math.cos(a), wing * Math.sin(a) + lift], [-flat, lift], [flat, lift], [flat + wing * Math.cos(a), wing * Math.sin(a) + lift]];
  };
  const quad = (p: number[], q: number[], r: number[], s: number[]) => rubber.push(...p, ...q, ...r, ...p, ...r, ...s);
  const N = Math.round(long * 5);
  for (let i = 0; i < N; i++) {
    const [x0, x1] = [(i / N) * long, ((i + 1) / N) * long];
    const [s0, s1] = [section(x0), section(x1)];
    for (let k = 0; k < 3; k++) {
      const p = (x: number, s: number[], d: number) => [x, s[1]! - d, s[0]!];
      quad(p(x0, s0[k]!, 0), p(x0, s0[k + 1]!, 0), p(x1, s1[k + 1]!, 0), p(x1, s1[k]!, 0));
      quad(p(x0, s0[k + 1]!, thick), p(x0, s0[k]!, thick), p(x1, s1[k]!, thick), p(x1, s1[k + 1]!, thick));
    }
    for (const k of [0, 3]) {
      const p = (x: number, s: number[], d: number) => [x, s[1]! - d, s[0]!];
      const [a, c, d, e] = [p(x0, s0[k]!, 0), p(x1, s1[k]!, 0), p(x1, s1[k]!, thick), p(x0, s0[k]!, thick)];
      if (k) quad(e, d, c, a);
      else quad(a, c, d, e);
    }
  }
  for (const [x, way] of [[long, 1], [0, -1]] as const) {
    for (let i = 0; i < 24; i++) {
      const p = (t: number, r: number, z: number) => [x + way * Math.sin(t) * r, 0.02 - R + Math.cos(t) * r, z];
      const [t0, t1] = [(i / 24) * Math.PI, ((i + 1) / 24) * Math.PI];
      if (way > 0) quad(p(t0, R, -wide), p(t0, R, wide), p(t1, R, wide), p(t1, R, -wide));
      else quad(p(t1, R, -wide), p(t1, R, wide), p(t0, R, wide), p(t0, R, -wide));
      for (const z of [-wide, wide]) {
        const [a, c, d, e] = [p(t0, R, z), p(t1, R, z), p(t1, R - thick, z), p(t0, R - thick, z)];
        if (z * way > 0) quad(e, d, c, a);
        else quad(a, c, d, e);
      }
    }
  }
  const y = 0.02 - 2 * R;
  kit.add("rubber", slab(long, thick, wide * 2, long / 2, y + thick / 2, 0, 0.002));
  const belt = new THREE.BufferGeometry();
  belt.setAttribute("position", new THREE.Float32BufferAttribute(rubber, 3));
  belt.computeVertexNormals();
  kit.add("rubber", belt);

  await breathe();
  // Stringers and the bracing between them.
  const out = wide + 0.09;
  const sets: number[] = [];
  for (let x = 0.75; x < long - 0.4; x += 1.05) sets.push(x);
  // A long belt stands on a truss, which starts where the belt is high enough to clear the ground.
  const clear = along.y > 0.01 ? (0.4 + 0.86 * up.y - b.from[1]) / along.y : -1;
  const truss = long > 7 ? sets.filter((x) => x >= clear) : [];
  for (const z of [-out, out]) {
    kit.add("galv", beam([-0.25, -0.24, z], [long + 0.1, -0.24, z], 0.16, "C", z > 0 ? Math.PI : 0));
    if (truss.length) kit.add("galv", beam([truss[0]! + 0.45, -0.86, z], [long + 0.1, -0.86, z], 0.1, "L"));
  }
  const [r, end] = [0.054, Math.sin(trough)];
  const rolls: { at: THREE.Matrix4; r: number; way: number }[] = [];
  const pose = (x: number, yy: number, z: number, tilt: number) => new THREE.Matrix4().makeRotationX(tilt).setPosition(x, yy, z);
  for (const x of sets) {
    await breathe();
    const drop = -thick - r;
    rolls.push({ at: pose(x, drop, 0, 0), r, way: 1 });
    for (const s of [-1, 1]) rolls.push({ at: pose(x + 0.0, drop + (wing / 2 + 0.02) * end, s * (flat + (wing / 2 + 0.02) * Math.cos(trough) + 0.014), -s * trough), r, way: 1 });
    // Its frame: a base angle, four posts and the clips the shafts drop into.
    kit.add("galv", beam([x, -0.17, -out], [x, -0.17, out], 0.06, "L"));
    for (const s of [-1, 1]) {
      kit.add("galv", slab(0.05, 0.12 + 0.0, 0.008, x, -0.1, s * (flat + 0.012)), slab(0.05, 0.16 + wing * end, 0.008, x, -0.09 + (wing * end) / 2, s * (wide - wing * (1 - Math.cos(trough)) + 0.045)));
      kit.add("steel", bolt(0.012).rotateX(-Math.PI / 2).translate(x, -0.14, s * (out - 0.03)));
    }
    if (truss.includes(x)) for (const z of [-out, out]) kit.add("galv", beam([x, -0.3, z], [x + 0.5, -0.84, z], 0.05, "L"), beam([x + 0.5, -0.84, z], [x + 1.02, -0.3, z], 0.05, "L"));
  }
  for (let x = 1.4; x < long - 0.6; x += 2.4) {
    rolls.push({ at: pose(x, y - r, 0, 0), r, way: -1 });
    for (const z of [-out, out]) kit.add("galv", slab(0.06, 0.24, 0.01, x, y + 0.02, z));
  }
  const length = { flat: flat * 2 - 0.02, wing };
  const wheels: { mesh: THREE.InstancedMesh; of: typeof rolls }[] = [];
  const group3 = [rolls.filter((_, i) => i < sets.length * 3 && i % 3 === 0), rolls.filter((_, i) => i < sets.length * 3 && i % 3), rolls.slice(sets.length * 3)];
  group3.forEach((of, i) => {
    if (!of.length) return;
    const m = new THREE.InstancedMesh(roll(r, i === 0 ? length.flat : i === 1 ? length.wing : wide * 2 + 0.04), f.steel, of.length);
    m.castShadow = m.receiveShadow = true;
    group.add(m);
    wheels.push({ mesh: m, of });
  });

  await breathe();
  // Pulleys: a lagged drum at the head, a winged one at the tail that sheds stones.
  const head = new THREE.Group();
  head.position.set(long, 0.02 - R, 0);
  const drum = new Kit<Finish>();
  drum.add("dark", turned([[0.05, -wide - 0.03], [R - thick, -wide - 0.03], [R - thick, wide + 0.03], [0.05, wide + 0.03]], 40));
  for (let i = 0; i < 18; i++) drum.add("rubber", slab(0.02, 0.006, wide * 2, 0, R - thick, 0, 0.001).rotateZ((i / 18) * Math.PI * 2));
  drum.add("bright", bar(0.045, wide * 2 + 0.62, 0, 0, 0.05, 24));
  drum.add("steel", hub(0.045, 0.1).translate(0, 0, wide + 0.05));
  const tail = new THREE.Group();
  tail.position.set(0, 0.02 - R, 0);
  const wings = new Kit<Finish>();
  for (let i = 0; i < 10; i++) wings.add("dark", slab(R - thick - 0.04, 0.012, wide * 2 + 0.04, (R - thick + 0.04) / 2, 0, 0).rotateZ((i / 10) * Math.PI * 2), slab(0.05, 0.014, wide * 2 + 0.04, 0, R - thick - 0.007, 0).rotateZ((i / 10) * Math.PI * 2 - Math.PI / 2));
  wings.add("bright", bar(0.035, wide * 2 + 0.44, 0, 0, 0, 20));
  tail.add(wings.build(f));
  await breathe();
  for (const [x, rr] of [[long, 0.045], [0, 0.035]] as const) for (const s of [-1, 1]) kit.add("body", pillow(rr, 0.07).translate(x, 0.02 - R, s * (wide + 0.13))), kit.add("galv", slab(0.34, 0.03, 0.12, x, 0.02 - R - 0.115, s * (wide + 0.13)), slab(0.3, Math.max(0.02, Math.abs(-0.32 - (0.02 - R - 0.13))), 0.03, x - (x ? 0.02 : 0), (-0.32 + 0.02 - R - 0.13) / 2, s * (wide + 0.1)));

  // The main belt shows its drive: a pinion on the motor's shaft and a wheel on the drum's.
  const near = wide + 0.3;
  let pinion: THREE.Object3D | undefined;
  if (o) {
    const { gap, module, wheel, pinion: few } = DRIVE;
    const toward = -2.2;
    drum.add("bright", gear(o.wheel, 0.09, module * (wheel / 2 - 1.25), 0.045).rotateZ(toward).translate(0, 0, near));
    pinion = mesh(gear(o.pinion, 0.1, module * (few / 2 - 1.25), 0.026), f.bright);
    const at = [long + gap * Math.cos(toward), 0.02 - R + gap * Math.sin(toward)] as const;
    pinion.position.set(at[0], at[1], near);
    pinion.userData.rest = toward + Math.PI + Math.PI / few;
    group.add(pinion);
    kit.add("body", motor(0.16, 0.6).translate(at[0], at[1], near - 0.52), pillow(0.026, 0.05).translate(at[0], at[1], near + 0.1));
    // Case: its back and rim, open toward the reader.
    const c = [long + (gap * Math.cos(toward)) / 3, 0.02 - R + (gap * Math.sin(toward)) / 3] as const;
    const outline = ring(0.46, 48, c[0], c[1]);
    const shell = new THREE.Shape(outline.map(([x, yy]) => new THREE.Vector2(x, yy)));
    shell.holes.push(new THREE.Path(ring(0.445, 48, c[0], c[1]).map(([x, yy]) => new THREE.Vector2(x, yy)).reverse()));
    kit.add("body", new THREE.ExtrudeGeometry(shell, { depth: 0.14, bevelEnabled: false }).translate(0, 0, near - 0.08) as G, plate(outline, 0.012, near - 0.085, [[long, 0.02 - R, 0.07], [at[0], at[1], 0.05]]));
    kit.add("cut", new THREE.ExtrudeGeometry(shell, { depth: 0.008, bevelEnabled: false }).translate(0, 0, near + 0.06) as G);
    kit.add("galv", slab(0.5, 0.03, 0.6, at[0], at[1] - 0.2, near - 0.5));
  }
  await breathe();
  head.add(drum.build(f));
  group.add(head, tail, kit.build(f));

  const dummy = new THREE.Object3D();
  const turn = new THREE.Matrix4();
  return {
    group,
    long,
    across,
    /** Where a point `x` along the belt is in the world, for posts that hold it up. */
    at: (x: number, yy = 0) => from.clone().addScaledVector(along, x).addScaledVector(up, yy),
    /** `run` is how far the belt has gone, in metres. */
    pose(run: number) {
      // The top goes toward +x, so the drums turn clockwise seen from the reader's side.
      head.rotation.z = -run / R;
      tail.rotation.z = -run / R;
      if (pinion) pinion.rotation.z = pinion.userData.rest + (run / R) * (DRIVE.wheel / DRIVE.pinion);
      for (const { mesh: m, of } of wheels) {
        of.forEach((w, i) => {
          dummy.matrix.copy(w.at).multiply(turn.makeRotationZ((-w.way * run) / w.r));
          m.setMatrixAt(i, dummy.matrix);
        });
        m.instanceMatrix.needsUpdate = true;
      }
    },
  };
}

/* ---------- The whole line ---------- */
export interface Motion {
  /** Shaft angle and pitman angle. */
  jaw: readonly [number, number];
  /** Sideways, up, tilt, shaft one, shaft two. */
  feeder: readonly number[];
  screen: readonly number[];
  /** Seconds the belts have run. */
  time: number;
}
/** The line seen from afar after `time` seconds. At full speed its shafts would blur, so they turn at a tenth of it. */
export function turning(time: number): Motion {
  const [jaw, one, two] = [JAW, FEEDER, SCREEN].map((m) => (m.rpm / 60) * 0.1 * time * 2 * Math.PI) as [number, number, number];
  return { jaw: [jaw, Math.sin(jaw) * 0.004], feeder: [0, 0, 0, one, -one], screen: [0, 0, 0, two, -two], time };
}
/** `away`: the belts that carry the products off, if not the usual four. */
export async function plant(f: Finishes, o: Outlines, away: readonly Belt[] = PRODUCTS) {
  const group = new THREE.Group();
  const jaw = await crusher(f);
  await breathe();
  const feed = await feeder(f, o);
  await breathe();
  const sort = await screen(f, o);
  await breathe();
  const main = await conveyor(f, MAIN, o);
  const products: Awaited<ReturnType<typeof conveyor>>[] = [];
  for (const b of away) products.push(await conveyor(f, b));
  await breathe();
  group.add(jaw.group, feed.group, sort.group, main.group, ...products.map((p) => p.group));
  const kit = new Kit<Finish>();
  // Chutes, with the walls toward the reader left as thin cut edges.
  for (const [name, plates] of Object.entries(CHUTES)) {
    for (const p of plates) {
      if (name === "skirts") {
        // They belong to the usual belts, and run along them.
        if (away !== PRODUCTS) continue;
        kit.add("body", slide(p));
        // Brackets from the belt's frame up to the back of the skirt.
        const belt = PRODUCTS.reduce((a, b) => (Math.abs(b.from[0] - p.at[0]) < Math.abs(a.from[0] - p.at[0]) ? b : a));
        const out = Math.sign(p.at[0] - belt.from[0]);
        for (const d of [-1.2, 0, 1.2]) {
          const [y, z] = [p.at[1] - Math.sin(p.roll!) * d, p.at[2] + Math.cos(p.roll!) * d];
          kit.add("galv", beam([belt.from[0] + out * 0.45, y - 0.3, z], [belt.from[0] + out * 0.45, y + 0.02, z], 0.05, "L"), beam([belt.from[0] + out * 0.47, y, z], [p.at[0] + out * 0.012, y, z], 0.05, "L"));
        }
        continue;
      }
      const wall = p.half[2] < 0.05;
      if (wall && p.at[2] > 0) continue;
      kit.add(wall ? "body" : "worn", slide(p));
      if (!wall) kit.add("cut", slide({ ...p, half: [p.half[0], p.half[1] + 0.002, 0.006], at: [p.at[0], p.at[1], p.at[2] + p.half[2]] }));
    }
  }
  await breathe();
  // Bents under the belts.
  const post = (p: THREE.Vector3, half: number, { x: ax, z: az }: THREE.Vector3, splay = 0.12, foot = 0.45) => {
    for (const s of [-half, half]) {
      const [x, z, out] = [p.x + s * ax, p.z + s * az, Math.sign(s) * splay];
      kit.add("galv", beam([x + out * ax, 0, z + out * az], [x, p.y, z], 0.15));
      kit.add("concrete", slab(foot, 0.24, foot, x + out * ax, 0.04, z + out * az, 0.02));
    }
    kit.add("galv", beam([p.x - half * ax, p.y, p.z - half * az], [p.x + half * ax, p.y, p.z + half * az], 0.14, "C"));
  };
  for (const x of [2.9, 6, 9]) post(main.at(x, -0.95), 0.66, main.across);
  for (const p of products) for (const x of [0.5, p.long / 2, p.long - 0.76]) post(p.at(x, p.long > 9 ? -0.95 : -0.36), 0.53, p.across, 0, 0.24);
  // The chutes hang from a frame of their own.
  // Its posts stand between the belts and beyond the last one.
  const [near, far, head] = [(PRODUCTS[1]!.from[0] + PRODUCTS[2]!.from[0]) / 2, PRODUCTS[0]!.from[0] + 0.75, 3.75];
  for (const x of [near, far]) kit.add("galv", beam([x, 0, -0.95], [x, head, -0.95], 0.18));
  kit.add("galv", beam([near - 1.45, head, -0.95], [far + 0.09, head, -0.95], 0.18), beam([near, head - 0.85, -0.95], [near + 0.8, head - 0.09, -0.95], 0.1, "L"), beam([far, head - 0.85, -0.95], [far - 0.8, head - 0.09, -0.95], 0.1, "L"));
  // The box that turns the rock down onto the top deck stands on its own two posts, behind the screen and clear of it.
  const [hx, hy] = [MAIN.to[0], MAIN.to[1]];
  for (const x of [hx - 0.08, hx + 1.12]) {
    kit.add("galv", beam([x, 0, -1.17], [x, hy + 0.78, -1.17], 0.14), slab(0.34, 0.02, 0.34, x, 0.18, -1.17));
    kit.add("concrete", slab(0.5, 0.24, 0.5, x, 0.04, -1.17, 0.02));
    for (const y of [hy + 0.3, hy + 0.7]) kit.add("galv", beam([x, y, -1.1], [x, y, -0.66], 0.09, "L"));
  }
  kit.add("galv", beam([hx - 0.08, hy + 0.7, -1.17], [hx + 1.12, hy + 0.7, -1.17], 0.1, "L"), beam([hx - 0.08, 0.4, -1.17], [hx + 1.12, 2.4, -1.17], 0.09, "L"));
  group.add(kit.build(f));
  return {
    group,
    pose(m: Motion) {
      jaw.pose(m.jaw[0], m.jaw[1]);
      feed.pose(m.feeder);
      sort.pose(m.screen);
      main.pose(m.time * MAIN.speed);
      products.forEach((p, i) => p.pose(m.time * away[i]!.speed));
    },
  };
}
export { PRESSURE };
