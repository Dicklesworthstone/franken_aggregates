/** Machines and works around a quarry: a blasthole drill, a truck scale, and a crane setting a bridge girder. */
import * as THREE from "three";
import { breathe } from "./lib";
import { bar, beam, bolts, Kit, plate, ring, roll, sheave, slab, turned, type G } from "./_parts";
import type { P3 } from "./_plan";
import type { Finish, Finishes } from "./_plant";

const { PI } = Math;
/** A solid of revolution standing on y. */
const post = (profile: [number, number][], sides = 32): G => turned(profile, sides).rotateX(-PI / 2);

/** A round tube from one place to another. */
function tube(from: P3, to: P3, r: number, sides = 10): G {
  const [a, b] = [new THREE.Vector3(...from), new THREE.Vector3(...to)];
  const [way, mid] = [b.clone().sub(a), a.clone().add(b).multiplyScalar(0.5)];
  const long = way.length();
  return bar(r, long, 0, 0, 0, sides).applyQuaternion(new THREE.Quaternion().setFromUnitVectors(new THREE.Vector3(0, 0, 1), way.divideScalar(long))).translate(mid.x, mid.y, mid.z);
}

/** One crawler track: shoes on a chain round a sprocket, an idler and its rollers. Runs along x. */
function crawler(kit: Kit<Finish>, long: number, r: number, wide: number, x: number, y: number, z: number) {
  const straight = long - 2 * r;
  const round = 2 * straight + 2 * PI * r;
  const n = Math.round(round / (r * 0.42));
  for (let i = 0; i < n; i++) {
    let s = (i / n) * round;
    let [px, py, a] = [0, 0, 0];
    if (s < straight) [px, py, a] = [s - straight / 2, -r, 0];
    else if ((s -= straight) < PI * r) [px, py, a] = [straight / 2 + r * Math.sin(s / r), -r * Math.cos(s / r), s / r];
    else if ((s -= PI * r) < straight) [px, py, a] = [straight / 2 - s, r, PI];
    else [px, py, a] = [-straight / 2 - r * Math.sin((s - straight) / r), r * Math.cos((s - straight) / r), PI + (s - straight) / r];
    // A shoe with its grouser, and the link behind it.
    kit.add("steel", slab(r * 0.38, 0.035, wide, 0, -0.03, 0, 0.004).rotateZ(a).translate(x + px, y + py, z), slab(0.03, 0.06, wide * 0.96, 0, -0.065, 0, 0.004).rotateZ(a).translate(x + px, y + py, z));
    kit.add("dark", slab(r * 0.4, 0.07, wide * 0.3, 0, 0.02, 0, 0.004).rotateZ(a).translate(x + px, y + py, z));
  }
  for (const s of [-1, 1]) kit.add("worn", bar(r * 0.8, wide * 0.32, x + (s * straight) / 2, y, z, 36)), kit.add("dark", bar(r * 0.34, wide * 0.72, x + (s * straight) / 2, y, z, 24));
  for (let i = 0; i < 6; i++) kit.add("worn", bar(r * 0.26, wide * 0.5, x + ((i + 0.5) / 6 - 0.5) * straight, y - r * 0.68, z, 20));
  kit.add("body", slab(straight * 1.02, r * 0.8, wide * 0.36, x, y + r * 0.1, z, 0.02));
}

export interface Drill {
  group: THREE.Group;
  /** `down`: how far the hole has gone, m. `turn`: angle of the rod. */
  pose(down: number, turn: number): void;
}
/** A 20 t crawler drill with its mast upright. The mast stands on the group's origin and the body runs back along +x. */
export function drill(f: Finishes): Drill {
  const kit = new Kit<Finish>();
  for (const z of [-1.05, 1.05]) crawler(kit, 3.6, 0.42, 0.4, 3.1, 0.47, z);
  // Frame, engine house with louvres and stack, cab with real glass lines, dust box behind.
  kit.add("body", slab(4.6, 0.4, 1.6, 3.3, 1.05, 0, 0.02), slab(2.5, 1.35, 1.75, 4.25, 1.95, -0.05, 0.05), slab(1, 1.1, 1.5, 5.95, 1.75, 0, 0.05));
  for (let i = 0; i < 9; i++) kit.add("dark", slab(0.09, 0.8, 0.03, 3.4 + i * 0.2, 2, 0.84, 0.004), slab(0.09, 0.8, 0.03, 3.4 + i * 0.2, 2, -0.94, 0.004));
  kit.add("steel", post([[0, 0], [0.07, 0], [0.07, 0.75], [0, 0.75]], 20).translate(4.9, 2.6, -0.45));
  kit.add("body", slab(1.25, 0.35, 1.25, 2.1, 1.5, 0.62, 0.02), slab(1.35, 0.12, 1.35, 2.1, 3.12, 0.62, 0.03));
  kit.add("dark", slab(1.16, 1.4, 1.16, 2.1, 2.36, 0.62, 0.02));
  for (const x of [1.5, 2.7]) for (const z of [0.02, 1.22]) kit.add("body", slab(0.09, 1.5, 0.09, x, 2.35, z, 0.01));
  kit.add("body", slab(0.06, 1.5, 0.06, 2.1, 2.35, 1.22, 0.01), post([[0, 0], [0.32, 0.3], [0.32, 1.1], [0, 1.2]], 24).translate(6.6, 1.2, 0.35));
  // Mast: a boxed channel nine metres tall with a rail on either side, its feed chain and foot.
  const [low, high] = [0.1, 9.1];
  for (const z of [-0.2, 0.2]) kit.add("yellow", beam([0.32, low, z], [0.32, high, z], 0.2, "C", z > 0 ? 0 : PI));
  for (let y = 0.5; y < high; y += 0.75) kit.add("yellow", slab(0.05, 0.09, 0.4, 0.42, y, 0, 0.004), beam([0.42, y, -0.18], [0.42, y + 0.75, 0.18], 0.05, "L"));
  kit.add("galv", slab(0.03, high - 0.4, 0.05, 0.3, high / 2, 0.07, 0.002), slab(0.03, high - 0.4, 0.05, 0.3, high / 2, -0.07, 0.002), bar(0.13, 0.12, 0.3, high - 0.1, 0, 24), bar(0.13, 0.12, 0.3, 0.32, 0, 24));
  // Boom that carries it, with its two rams.
  kit.add("body", beam([2, 1.3, -0.35], [0.7, 3.2, -0.05], 0.34, "box"), slab(0.5, 0.9, 0.5, 0.62, 3.3, 0, 0.03));
  kit.add("steel", bar(0.075, 1.5, 0, 0, 0, 20).rotateY(PI / 2).rotateZ(-0.95).translate(1.5, 1.75, 0.12));
  kit.add("bright", bar(0.045, 0.9, 0, 0, 0, 18).rotateY(PI / 2).rotateZ(-0.95).translate(0.95, 2.5, 0.12));
  // Rods waiting in their carousel, the hood round the hole and its hose.
  for (let i = 0; i < 5; i++) kit.add("worn", post([[0, 0], [0.045, 0], [0.045, 3.6], [0, 3.6]], 16).translate(0.36 + 0.14 * Math.cos(i * 1.25), 4.4, -0.46 + 0.14 * Math.sin(i * 1.25)));
  for (const y of [4.6, 7.8]) kit.add("yellow", post([[0, 0], [0.21, 0], [0.21, 0.05], [0, 0.05]], 28).translate(0.36, y, -0.46));
  kit.add("rubber", post([[0.17, 0], [0.24, 0], [0.24, 0.42], [0.17, 0.42]], 28));
  const hose = new THREE.CatmullRomCurve3([new THREE.Vector3(0.22, 0.4, 0.1), new THREE.Vector3(0.9, 1.6, 0.9), new THREE.Vector3(3.2, 3, 0.95), new THREE.Vector3(5.6, 3.05, 0.5), new THREE.Vector3(6.6, 2.4, 0.35)]);
  kit.add("rubber", new THREE.TubeGeometry(hose, 60, 0.085, 14));
  const group = kit.build(f);
  // The head slides down the mast and turns the rod.
  const head = new Kit<Finish>().add("body", slab(0.46, 0.8, 0.5, 0.12, 0.35, 0, 0.03)).add("dark", bar(0.13, 0.34, 0.1, 0.92, 0, 26).rotateX(0), slab(0.3, 0.2, 0.62, 0.32, 0.35, 0, 0.01)).build(f);
  const rod = new Kit<Finish>()
    .add("worn", post([[0, 0], [0.045, 0], [0.045, -7.6], [0, -7.6]], 18))
    .add("bright", ...[0, 1, 2, 3].map((i) => slab(0.03, 0.22, 0.012, 0.046, -0.25, 0, 0.002).rotateY((i * PI) / 2)), post([[0, 0.02], [0.075, 0.02], [0.075, -0.1], [0, -0.1]], 22))
    .build(f);
  const over = new THREE.Group();
  over.add(head, rod);
  group.add(over);
  return {
    group,
    pose(down, turn) {
      over.position.y = 8 - down;
      rod.rotation.y = turn;
    },
  };
}

/** A 70 ft truck scale: a steel deck on its load cells between guide rails, and the house beside it. Runs along x, centred. */
export function truckScale(f: Finishes): THREE.Group {
  const kit = new Kit<Finish>();
  const [long, wide] = [21.4, 3.4];
  kit.add("concrete", slab(long + 1, 0.3, 0.5, 0, 0.1, wide / 2 + 0.35, 0.02), slab(long + 1, 0.3, 0.5, 0, 0.1, -wide / 2 - 0.35, 0.02));
  for (const s of [-1, 1]) kit.add("concrete", plate([[0, 0], [7, 0], [0, 0.42]], wide + 1, -(wide + 1) / 2).scale(s, 1, 1).translate(s * (long / 2 + 0.02), 0, 0));
  for (let i = 0; i < 3; i++) {
    const x = ((i - 1) * long) / 3;
    kit.add("galv", slab(long / 3 - 0.03, 0.05, wide, x, 0.4, 0, 0.004));
    for (const z of [-1.2, -0.4, 0.4, 1.2]) kit.add("steel", beam([x - long / 6, 0.24, z], [x + long / 6, 0.24, z], 0.26));
  }
  // Load cells: a pair at every joint.
  for (let i = 0; i < 4; i++) for (const z of [-1.55, 1.55]) kit.add("bright", post([[0, 0], [0.09, 0], [0.09, 0.05], [0.05, 0.08], [0.05, 0.14], [0.09, 0.17], [0, 0.17]], 22).translate((i / 3 - 0.5) * (long - 0.7), 0.05, z));
  for (const z of [-wide / 2 - 0.05, wide / 2 + 0.05]) {
    for (let x = -long / 2 + 0.4; x <= long / 2 - 0.3; x += 2.05) kit.add("yellow", slab(0.09, 0.62, 0.09, x, 0.7, z, 0.006));
    kit.add("yellow", bar(0.05, long - 0.6, 0, 0, 0, 16).rotateY(PI / 2).translate(0, 0.98, z));
  }
  const house = [16.4, 0, -4.4] as const;
  kit.add("concrete", slab(6.4, 0.3, 3.4, house[0], 0.12, house[2], 0.02));
  kit.add("body", slab(6, 2.7, 3, house[0], 1.6, house[2], 0.03), slab(6.5, 0.16, 3.6, house[0], 3.02, house[2], 0.03));
  for (let x = -2.7; x <= 2.7; x += 0.36) kit.add("body", slab(0.05, 2.6, 0.03, house[0] + x, 1.6, house[2] + 1.51, 0.004));
  kit.add("dark", slab(2.2, 1.1, 0.06, house[0] + 0.9, 1.95, house[2] + 1.53, 0.01), slab(0.95, 2.1, 0.06, house[0] - 1.9, 1.3, house[2] + 1.53, 0.01));
  kit.add("bright", slab(2.4, 0.08, 0.1, house[0] + 0.9, 2.55, house[2] + 1.56, 0.01), slab(2.4, 0.08, 0.1, house[0] + 0.9, 1.36, house[2] + 1.56, 0.01), slab(0.05, 1.1, 0.1, house[0] + 0.9, 1.95, house[2] + 1.56, 0.01));
  // The big display a driver reads.
  kit.add("galv", slab(0.12, 4.6, 0.12, 12.2, 2.3, -2.9, 0.01));
  kit.add("dark", slab(1.7, 0.62, 0.22, 12.2, 4.6, -2.9, 0.03));
  return kit.build(f);
}

export interface Crane {
  group: THREE.Group;
  /** Moves on by `dt` seconds. The girder swings on its ropes by the pendulum's own equation. */
  step(dt: number, time: number): void;
}
/**
 * A 250 t lattice-boom crawler at the group's origin with its boom toward +x, holding a girder over the
 * bearing it goes to. `reach` and `high` place the boom tip.
 */
export async function crane(f: Finishes, reach: number, high: number, girder: number, hang: number): Promise<Crane> {
  const group = new THREE.Group();
  const under = new Kit<Finish>();
  for (const z of [-3.1, 3.1]) crawler(under, 8.8, 0.62, 1.05, 0, 0.72, z);
  under.add("body", slab(3, 0.8, 5.4, 0, 1.1, 0, 0.04), post([[0, 0], [1.5, 0], [1.5, 0.34], [0, 0.34]], 48).translate(0, 1.5, 0));
  under.add("dark", post([[1.52, 0], [1.6, 0], [1.6, 0.2], [1.52, 0.2]], 48).translate(0, 1.56, 0));
  const upper = new THREE.Group();
  const top = new Kit<Finish>();
  const Y = 1.86;
  top.add("body", slab(8.2, 0.5, 2.9, -1.6, Y + 0.25, 0, 0.04), slab(3.6, 1.7, 2.7, -2.6, Y + 1.35, 0, 0.06), slab(1.7, 1.9, 1.05, 1.7, Y + 1.4, 1.95, 0.05));
  top.add("dark", slab(1.5, 1.05, 0.9, 1.86, Y + 1.7, 1.98, 0.03), slab(0.05, 1.05, 0.92, 2.56, Y + 1.7, 1.98, 0.01));
  for (let i = 0; i < 7; i++) top.add("galv", slab(1.5, 0.62, 3.6, -5.2, Y + 0.6 + i * 0.64, 0, 0.03));
  for (const x of [-0.6, 0.55]) top.add("worn", sheaveDrum().translate(x, Y + 1, 0));
  const foot: P3 = [1.9, Y + 0.55, 0];
  const mast: P3 = [-3.4, Y + 7.4, 0];
  for (const z of [-0.9, 0.9]) top.add("yellow", beam([0.8, Y + 0.6, z], [mast[0], mast[1], z * 0.7], 0.22, "box"), beam([-4.6, Y + 0.6, z], [mast[0], mast[1], z * 0.7], 0.16, "box"));
  top.add("bright", bar(0.3, 1.7, mast[0], mast[1], 0, 26));
  await breathe();
  // Boom: four chords laced on every side, in sections pinned end to end. The heel narrows in height only,
  // so that its two feet stand wide apart; the top narrows both ways, straight to the head.
  const tip = new THREE.Vector3(reach, high, 0);
  const along = tip.clone().sub(new THREE.Vector3(...foot));
  const long = along.length();
  const lean = Math.atan2(along.y, along.x);
  const boom = new Kit<Finish>();
  const [bays, heel, head] = [Math.round(long / 1.6), 4, 6];
  const narrow = (i: number, least: number) => least + (1 - least) * Math.min(1, (bays - i) / head);
  const at = (i: number, a: number, b: number): P3 => [(i / bays) * long, a * 0.95 * Math.min(narrow(i, 0.34), 0.16 + (0.84 * i) / heel), b * 0.95 * narrow(i, 0.42)];
  const middle = bays - heel - head;
  const joints = [heel, heel + Math.round(middle / 3), heel + Math.round((2 * middle) / 3), bays - head];
  const corners = [[1, 1], [1, -1], [-1, 1], [-1, -1]] as const;
  for (let i = 0; i < bays; i++) {
    await breathe();
    for (const [a, b] of corners) boom.add("yellow", tube(at(i, a, b), at(i + 1, a, b), 0.058, 14));
    const k = i % 2 ? 1 : -1;
    for (const s of [-1, 1]) boom.add("yellow", tube(at(i, k, s), at(i + 1, -k, s), 0.028), tube(at(i, s, k), at(i + 1, s, -k), 0.028));
  }
  for (const i of joints) {
    for (const s of [-1, 1]) boom.add("yellow", tube(at(i, -1, s), at(i, 1, s), 0.034), tube(at(i, s, -1), at(i, s, 1), 0.034));
    for (const [a, b] of corners) {
      const [x, y, z] = at(i, a, b);
      boom.add("yellow", slab(0.42, 0.2, 0.17, x, y, z, 0.015));
      boom.add("steel", bar(0.045, 0.26, x - 0.09, y, z, 14), bar(0.045, 0.26, x + 0.09, y, z, 14));
    }
  }
  for (const s of [-1, 1]) boom.add("steel", bar(0.17, 0.34, 0, 0, s * 0.95, 22));
  boom.add("steel", slab(0.9, 0.7, 0.8, long, 0, 0, 0.03));
  for (const z of [-0.24, 0, 0.24]) boom.add("bright", sheave(0.36, 1, 0.06).translate(long + 0.35, -0.15, z));
  const arm = boom.build(f);
  arm.position.set(...foot);
  arm.rotation.z = lean;
  // Pendants from the mast to the tip, and the lead of the hoist rope along the boom.
  const lines = new Kit<Finish>();
  for (const z of [-0.5, 0.5]) lines.add("steel", beam([mast[0], mast[1], z], [reach - 0.4, high + 0.35, z * 0.7], 0.045, "box"));
  lines.add("steel", beam([-0.6, Y + 1.5, 0], [reach + 0.2, high + 0.4, 0], 0.03, "box"));
  upper.add(top.build(f), arm, lines.build(f));

  await breathe();
  // What hangs from it: falls of rope, the block with its hook, slings and a plate girder.
  const load = new THREE.Group();
  load.position.set(reach + 0.35, high - 0.2, 0);
  const hung = new Kit<Finish>();
  const block = -hang;
  for (const [x, z] of [[-0.14, -0.2], [0.14, -0.2], [-0.14, 0.2], [0.14, 0.2]] as const) hung.add("steel", beam([x, 0, z], [x, block + 0.5, z], 0.026, "box"));
  hung.add("yellow", slab(0.5, 0.95, 0.12, 0, block + 0.1, -0.3, 0.03), slab(0.5, 0.95, 0.12, 0, block + 0.1, 0.3, 0.03));
  for (const z of [-0.14, 0.14]) hung.add("bright", sheave(0.32, 1, 0.06).translate(0, block + 0.2, z));
  hung.add("steel", new THREE.TorusGeometry(0.2, 0.06, 14, 30, PI * 1.45).rotateZ(PI * 0.8).translate(0, block - 0.72, 0), bar(0.07, 0.45, 0, 0, 0, 16).rotateX(PI / 2).translate(0, block - 0.45, 0));
  const deep = 1.5;
  const drop = block - 4.6;
  for (const s of [-1, 1]) hung.add("steel", beam([0, block - 0.9, 0], [s * girder * 0.24, drop, 0], 0.045, "box"));
  // The girder itself: web, flanges and stiffeners.
  hung.add("worn", slab(girder, 0.05, 0.46, 0, drop - 0.03, 0, 0.004), slab(girder, 0.06, 0.52, 0, drop - deep, 0, 0.004), slab(girder, deep, 0.02, 0, drop - deep / 2, 0, 0.002));
  for (let x = -girder / 2 + 0.3; x <= girder / 2 - 0.2; x += 1.9) hung.add("worn", slab(0.016, deep, 0.4, x, drop - deep / 2, 0, 0.002));
  for (const x of [-girder / 2 + 0.25, girder / 2 - 0.25]) hung.add("steel", ...bolts(0.024, ring(0.5, 10, x, drop - deep / 2), 0.02));
  load.add(hung.build(f));
  upper.add(load);
  group.add(under.build(f), upper);

  /** Swing of the load, along the boom and across it, and how fast each is changing. */
  const swing = [0.006, 0.004];
  const rate = [0, 0];
  const length = -(drop - deep / 2);
  const slew = (t: number) => 0.035 * Math.sin((t * 2 * PI) / 46);
  return {
    group,
    step(dt, time) {
      const turn = slew(time);
      upper.rotation.y = turn;
      // The tip's own acceleration, across the boom, drives the swing; the rope's friction ends it.
      const push = ((slew(time + 0.05) - 2 * turn + slew(time - 0.05)) / 0.0025) * reach;
      for (let left = Math.min(dt, 0.1); left > 0; left -= 0.01) {
        const h = Math.min(left, 0.01);
        for (const k of [0, 1] as const) {
          rate[k]! += h * (-(9.81 / length) * Math.sin(swing[k]!) - 0.06 * rate[k]! - (k ? push / length : 0));
          swing[k]! += h * rate[k]!;
        }
      }
      load.rotation.set(swing[1]!, 0, swing[0]!);
    },
  };
}
const sheaveDrum = (): G => roll(0.42, 1.7);
