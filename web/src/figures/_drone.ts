/**
 * The survey drone at its true size: a Phantom 4 RTK, taken from the four views on page 9 of its manual,
 * where the 350 mm between its motors sets the scale. `engine/motion/drone.rs` flies it, with its rotors
 * on the same centres and at the same lean. x is to its left, y up and z forward; the origin is the middle
 * of its mass.
 */
import * as THREE from "three";
import { ARM, CANT, DISC, EYE, MIDDLE, RADIUS, ROTORS } from "./_craft";
import { mergeGeometries, mergeVertices } from "three/examples/jsm/utils/BufferGeometryUtils.js";
import { breathe } from "./lib";
import { bar, Kit, plain, slab, turned, type G } from "./_parts";

type P2 = readonly [number, number];
type P3 = readonly [number, number, number];

/** A solid of revolution standing on y, from (radius, height) pairs. */
const post = (profile: P2[], sides: number) => turned(profile, sides).rotateX(-Math.PI / 2);
/** Value at `x` of a smooth line through points, held at its ends. */
function through(points: readonly P2[], x: number) {
  if (x <= points[0]![0]) return points[0]![1];
  const slope = (i: number) => {
    const [a, b] = [points[Math.max(0, i - 1)]!, points[Math.min(points.length - 1, i + 1)]!];
    return i === 0 || i === points.length - 1 ? 0 : (b[1] - a[1]) / (b[0] - a[0]);
  };
  for (let i = 1; i < points.length; i++) {
    const [[a, p], [b, q]] = [points[i - 1]!, points[i]!];
    if (x > b) continue;
    const [w, t] = [b - a, (x - a) / (b - a)];
    const [t2, t3] = [t * t, t * t * t];
    return p * (2 * t3 - 3 * t2 + 1) + slope(i - 1) * w * (t3 - 2 * t2 + t) + q * (3 * t2 - 2 * t3) + slope(i) * w * (t3 - t2);
  }
  return points.at(-1)![1];
}
/** Copies of a rotor drawn across the time that one picture on the screen stands for. */
const [GHOSTS, PICTURE] = [36, 1 / 60];

type Finish = "shell" | "dark" | "metal" | "copper" | "glass" | "lens" | "red" | "green" | "white" | "grille";

/* ---------- The shell ---------- */
/** One quarter of its edge seen from below, mm to its side and ahead, from the middle of its nose round to its flank. */
const EDGE: P2[] = [
  [0, 56.5], [15.6, 55.4], [30, 61], [45.3, 69.5], [70, 86.9], [94.8, 106.7], [101.5, 117], [107.2, 128.9], [114.6, 137.4], [123.75, 140.4],
  [133, 138.2], [139.4, 131.5], [141, 123.75], [139, 115.8], [134.4, 111.1], [127, 105.2], [109.6, 94.2], [94.8, 78.2], [79.9, 59.2], [67.6, 42.3], [55.2, 23.8], [51, 10], [49.7, 0],
];
/** Height of the ridge of its top, and of the keel beneath, over the line where the halves meet, by distance from the middle, m. */
const RIDGE: P2[] = [[0, 0.0345], [0.03, 0.0342], [0.066, 0.0285], [0.11, 0.0212], [0.15, 0.0125], [0.168, 0.0068], [0.2, 0.0056]];
const KEEL: P2[] = [[0, 0.0345], [0.05, 0.0325], [0.075, 0.0268], [0.103, 0.0222], [0.14, 0.013], [0.16, 0.009], [0.2, 0.008]];
/** The rim stands this high over the joint, and this far under it. */
const [LIP, UNDER] = [0.0052, 0.0008];

const quarter = new THREE.CatmullRomCurve3(EDGE.map(([x, z]) => new THREE.Vector3(x / 1000, 0, z / 1000)), false, "centripetal").getSpacedPoints(90).map(({ x, z }): P2 => [x, z]);
const outline = (() => {
  const right = quarter.toReversed().map(([x, z]): P2 => [x, -z]);
  const turned = (q: P2[]) => q.map(([x, z]): P2 => [-x, -z]);
  // Round the whole of it, without the points the quarters share.
  return [quarter, right, turned(quarter), turned(right)].flatMap((q) => q.slice(0, -1));
})();
/** How far a point is in from the edge. */
function inside(x: number, z: number) {
  let best = Infinity;
  for (let i = 0; i < outline.length; i++) {
    const [[ax, az], [bx, bz]] = [outline[i]!, outline[(i + 1) % outline.length]!];
    const [dx, dz] = [bx - ax, bz - az];
    const t = Math.min(1, Math.max(0, ((x - ax) * dx + (z - az) * dz) / (dx * dx + dz * dz)));
    best = Math.min(best, (x - ax - t * dx) ** 2 + (z - az - t * dz) ** 2);
  }
  return Math.sqrt(best);
}
/** How far in the middle of an arm is from its edges, by distance from the middle of the craft, every 2 mm. */
const MIDRIB = Array.from({ length: 100 }, (_, i) => inside((i * 0.002) / Math.SQRT2, (i * 0.002) / Math.SQRT2));
/** Height of the top of the shell there, or of its underside: full along the arms, and rounding over to the rim. */
function skin(x: number, z: number, top: boolean) {
  const r = Math.hypot(x, z);
  const [i, f] = [Math.min(98, Math.floor(r / 0.002)), r / 0.002];
  const t = Math.min(1, inside(x, z) / Math.max(0.004, MIDRIB[i]! + (MIDRIB[i + 1]! - MIDRIB[i]!) * (f - i)));
  const dome = (1 - (1 - t) ** (top ? 2.1 : 2.8)) ** (top ? 0.78 : 0.6);
  return top ? LIP + (through(RIDGE, r) - LIP) * dome : -UNDER - (through(KEEL, r) - UNDER) * dome;
}
/** The top of the shell, or its underside: a net laid along each arm, from the middle of the craft to the end of its pod. */
async function half(top: boolean): Promise<G> {
  const [rows, across] = [64, 24];
  const end = Math.max(...quarter.map(([x, z]) => (x + z) / Math.SQRT2));
  /** Half the width of the arm on one side of its middle line, `d` along it. Near the middle of the craft its neighbour takes over. */
  const edge = [1, -1].map((side) => {
    const line = quarter
      .map(([x, z]): P2 => [(x + z) / Math.SQRT2, ((z - x) * side) / Math.SQRT2])
      .filter(([, c]) => c >= -0.0004)
      .sort((a, b) => a[0] - b[0]);
    return (d: number) => {
      if (d <= line[0]![0]) return d;
      const i = line.findIndex(([at]) => at >= d);
      if (i < 1) return 0;
      const [[a, p], [b, q]] = [line[i - 1]!, line[i]!];
      return Math.max(0, p + ((q - p) * (d - a)) / Math.max(1e-9, b - a));
    };
  });
  const along = Array.from({ length: rows + 1 }, (_, i) => end * Math.sin((i / rows) * Math.PI * 0.5) ** 0.9);
  // One row through each corner where the arm's own edge begins, at the nose and at the flank.
  for (const [x, z] of [quarter[0]!, quarter.at(-1)!]) {
    const corner = (x + z) / Math.SQRT2;
    along[along.reduce((best, d, i) => (Math.abs(d - corner) < Math.abs(along[best]! - corner) ? i : best), 0)] = corner;
  }
  const parts: G[] = [];
  for (const [sx, sz] of ROTORS) {
    await breathe();
    const at = new Float32Array((rows + 1) * (across + 1) * 3);
    const list: number[] = [];
    for (let i = 0; i <= rows; i++) {
      const d = along[i]!;
      for (let j = 0; j <= across; j++) {
        const s = Math.sin((j / across - 0.5) * Math.PI);
        const c = s * edge[s > 0 ? 0 : 1]!(d);
        const [x, z] = [(d - c) / Math.SQRT2, (d + c) / Math.SQRT2];
        at.set([sx * x, skin(x, z, top), sz * z], (i * (across + 1) + j) * 3);
        if (i === rows || j === across) continue;
        const [a, b, e, f] = [i * (across + 1) + j, i * (across + 1) + j + 1, (i + 1) * (across + 1) + j, (i + 1) * (across + 1) + j + 1];
        list.push(...(sx * sz > 0 === top ? [a, b, e, b, f, e] : [a, e, b, b, e, f]));
      }
    }
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.BufferAttribute(at, 3));
    g.setIndex(list);
    parts.push(g);
  }
  await breathe();
  // Welded where the four meet, so that light runs over the joins.
  const g = mergeVertices(mergeGeometries(parts)!, 2e-5);
  g.computeVertexNormals();
  return plain(g.toNonIndexed());
}
/** How far out its flank is, at a height and a place along it. */
function flank(y: number, z: number) {
  let [near, far] = [0.02, 0.0497];
  for (let i = 0; i < 24; i++) {
    const x = (near + far) / 2;
    if (skin(x, z, false) < y) near = x;
    else far = x;
  }
  return near;
}
/** The upright rim round the edge, between two heights, `out` proud of it. */
function rim(low: number, high: number, out = 0): G {
  const at: number[] = [];
  const point = ([x, z]: P2, y: number) => {
    const r = Math.hypot(x, z);
    return [x * (1 + out / r), y, z * (1 + out / r)];
  };
  outline.forEach((p, i) => {
    const q = outline[(i + 1) % outline.length]!;
    const [a, b, c, d] = [point(p, low), point(q, low), point(q, high), point(p, high)];
    at.push(...a, ...b, ...c, ...a, ...c, ...d);
  });
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
  g.computeVertexNormals();
  return plain(g);
}

/** A bar swept through points, its section a rounded block: across x, and across the line it follows. */
function sweep(path: readonly (readonly [...P3, wide: number, deep: number])[], steps: number, around = 20): G {
  const line = new THREE.CatmullRomCurve3(path.map(([x, y, z]) => new THREE.Vector3(x, y, z)), false, "centripetal");
  const size = new THREE.CatmullRomCurve3(path.map(([, , , w, d]) => new THREE.Vector3(w / 2, d / 2, 0)), false, "centripetal");
  const at = new Float32Array((steps + 1) * around * 3);
  const list: number[] = [];
  const out = new THREE.Vector3();
  const side = new THREE.Vector3(1, 0, 0);
  for (let i = 0; i <= steps; i++) {
    const [p, s, ahead] = [line.getPoint(i / steps), size.getPoint(i / steps), line.getTangent(i / steps)];
    out.crossVectors(ahead, side).normalize();
    for (let j = 0; j < around; j++) {
      const a = (j / around) * Math.PI * 2;
      const square = (v: number) => Math.sign(v) * Math.abs(v) ** 0.55;
      const [u, v] = [square(Math.cos(a)) * s.x, square(Math.sin(a)) * s.y];
      at.set([p.x + u, p.y + out.y * v, p.z + out.z * v], (i * around + j) * 3);
      if (i === steps) continue;
      const [c, d, e, f] = [i * around + j, i * around + ((j + 1) % around), (i + 1) * around + j, (i + 1) * around + ((j + 1) % around)];
      list.push(c, d, e, d, f, e);
    }
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.BufferAttribute(at, 3));
  g.setIndex(list);
  g.computeVertexNormals();
  return plain(g.toNonIndexed());
}

/* ---------- The propeller ---------- */
/** Its blade from above, mm: distance from the hub, then how far its front and its back edge stand off the line through both blades. */
const BLADE: readonly (readonly [number, number, number])[] = [
  [8, -5.4, 5.4], [13.5, -7.2, 10.4], [20.4, -8.6, 15], [29.1, -9.5, 18.5], [37, -9.6, 18], [45, -9, 16.4], [54.5, -8.2, 14.6], [67.5, -7.5, 12], [83.9, -6.8, 9.3], [96.3, -6.3, 7.3], [108, -6, 5.6], [115, -5.6, 4.2], [118, -4.4, 2.2], [119.3, -2.6, 0],
];
/** A blade along +z of 5 inches of pitch. `way` 1 turns clockwise from above. */
function blade(way: number): G {
  const [rows, n] = [44, 11];
  const [front, back] = [1, 2].map((k) => BLADE.map((b): P2 => [b[0], b[k]!]));
  const reach = BLADE.at(-1)![0];
  const at = new Float32Array((rows + 1) * n * 2 * 3);
  const list: number[] = [];
  const straight = (points: P2[], x: number) => {
    const i = Math.max(1, points.findIndex(([r]) => r >= x));
    const [[a, p], [b, q]] = [points[i - 1]!, points[i]!];
    return p + ((q - p) * (x - a)) / (b - a);
  };
  for (let i = 0; i <= rows; i++) {
    const r = 8 + (reach - 8) * (1 - (1 - i / rows) ** 1.35);
    const [lead, trail] = [straight(front!, r), straight(back!, r)];
    const pitch = Math.min(0.62, Math.atan2(127, Math.PI * 2 * r));
    const thick = 0.13 - 0.06 * (r / reach);
    for (let j = 0; j < n * 2; j++) {
      // Along the top from the front edge to the back, then home underneath.
      const u = j < n ? j / (n - 1) : (n * 2 - 1 - j) / (n - 1);
      const x = lead + (trail - lead) * u ** 1.25;
      const v = u ** 1.25;
      const body = thick * 2.6 * Math.sqrt(v) * (1 - v);
      const bow = 0.05 * 4 * v * (1 - v);
      const y = (trail - lead) * (bow + (j < n ? body * 0.6 : -body * 0.4));
      // The front edge meets the air first, so it stands higher.
      const [c, s] = [Math.cos(pitch), Math.sin(pitch)];
      at.set([(way * (x * c + y * s)) / 1000, (y * c - x * s + 0.9 * (r / reach) ** 2) / 1000, ((r / reach) * RADIUS * 1000) / 1000], (i * n * 2 + j) * 3);
      if (i === rows) continue;
      const m = n * 2;
      const [a, b, d, e] = [i * m + j, i * m + ((j + 1) % m), (i + 1) * m + j, (i + 1) * m + ((j + 1) % m)];
      list.push(...(way > 0 ? [a, d, b, b, d, e] : [a, b, d, b, e, d]));
    }
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.BufferAttribute(at, 3));
  g.setIndex(list);
  g.computeVertexNormals();
  return plain(g.toNonIndexed());
}

/** Half the outline of the tray of electronics under its belly, mm to the side and ahead. */
const TRAY: P2[] = [[0, 53], [22, 52.6], [35, 50], [41, 42], [42.5, 28], [41.5, 12], [39, 4], [42, -6], [46, -20], [45.5, -34], [42, -46], [30, -50.6], [0, -51.4]];
/** That tray, narrower toward the bottom: heights, and the share of its outline there. */
function tray(levels: P2[]): G {
  const n = 120;
  const round = [...TRAY, ...TRAY.slice(1, -1).toReversed().map(([x, z]): P2 => [-x, z])];
  const line = new THREE.CatmullRomCurve3(round.map(([x, z]) => new THREE.Vector3(x / 1000, 0, z / 1000)), true, "centripetal").getSpacedPoints(n);
  const at: number[] = [];
  const list: number[] = [];
  levels.forEach(([y, k], i) => {
    for (let j = 0; j < n; j++) {
      at.push(line[j]!.x * k, y, line[j]!.z * (0.4 + 0.6 * k));
      if (i === 0) continue;
      const [a, b, c, d] = [(i - 1) * n + j, (i - 1) * n + ((j + 1) % n), i * n + j, i * n + ((j + 1) % n)];
      list.push(a, b, c, b, d, c);
    }
  });
  const last = at.length / 3;
  at.push(0, levels.at(-1)![0], 0);
  for (let j = 0; j < n; j++) list.push(last - n + j, last - n + ((j + 1) % n), last);
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
  g.setIndex(list);
  g.computeVertexNormals();
  return plain(g.toNonIndexed());
}
/** A field of small round holes, for the grille over its fan. */
function holes(kit: Kit<Finish>, y: number) {
  for (let i = -8; i <= 8; i++) {
    for (let k = -9; k <= 6; k++) {
      const [x, z] = [(i + (k & 1) / 2) * 0.0043, k * 0.0037 - 0.006];
      if (Math.abs(x) > 0.0275 || (Math.abs(x) < 0.0165 && z > -0.018)) continue;
      kit.add("dark", post([[0.0013, 0], [0, 0]], 8).rotateX(Math.PI).translate(x, y, z));
    }
  }
}

export interface Craft {
  group: THREE.Group;
  /** Place, turn (x, y, z, w), then angle and speed of each rotor, as the physics reports them. */
  pose(at: THREE.Vector3, turn: THREE.Quaternion, rotors: readonly (readonly [number, number])[]): void;
}
export async function craft(): Promise<Craft> {
  const lamp = (color: string) => new THREE.MeshBasicMaterial({ color, toneMapped: false });
  const paint: Record<Finish, THREE.Material> = {
    shell: new THREE.MeshPhysicalMaterial({ color: "#e9e9e6", roughness: 0.3, clearcoat: 0.7, clearcoatRoughness: 0.18 }),
    white: new THREE.MeshPhysicalMaterial({ color: "#d9dad8", roughness: 0.46, clearcoat: 0.2 }),
    grille: new THREE.MeshStandardMaterial({ color: "#9a9d9f", roughness: 0.5, metalness: 0.35 }),
    dark: new THREE.MeshStandardMaterial({ color: "#1a1b1d", roughness: 0.62 }),
    metal: new THREE.MeshStandardMaterial({ color: "#c3c6c9", roughness: 0.26, metalness: 1 }),
    copper: new THREE.MeshStandardMaterial({ color: "#b4622c", roughness: 0.4, metalness: 0.9 }),
    glass: new THREE.MeshPhysicalMaterial({ color: "#07090c", roughness: 0.05, metalness: 0.1, clearcoat: 1 }),
    lens: new THREE.MeshPhysicalMaterial({ color: "#10182c", roughness: 0.02, metalness: 0.55, clearcoat: 1, iridescence: 1, iridescenceIOR: 1.8 }),
    red: lamp("#ff3b22"),
    green: lamp("#5dff6e"),
  };
  const kit = new Kit<Finish>();
  kit.add("shell", await half(true), await half(false), rim(-UNDER, LIP));
  kit.add("dark", rim(-0.0005, 0.0004, 0.00012));

  await breathe();
  // The mast its satellite antenna sits in.
  kit.add("dark", post([[0.0246, 0.0322], [0.0246, 0.0342], [0.0235, 0.0346]], 56));
  kit.add("white", post([[0.0231, 0.033], [0.0222, 0.0584], [0.021, 0.0622], [0.0185, 0.0634], [0, 0.0636]], 56));
  kit.add("dark", post([[0.02236, 0.0582], [0.0223, 0.0586]], 56));

  // The battery, slid in from behind: its face, the grips that release it, four lamps and the button.
  const pack = (z: number, k: number, r: number): [P2, P2, number, number] => [[-0.0145 * k + 0.0125 * (1 - k), 0.0395 * k + 0.0125 * (1 - k)], [0.0395 * k, 0.0405 * k], r * k, z];
  const face = [pack(-0.03, 0.97, 0.013), pack(-0.062, 1, 0.014), pack(-0.0705, 0.965, 0.0145), pack(-0.0738, 0.88, 0.0145), pack(-0.075, 0.7, 0.012)];
  {
    const [at, list]: [number[], number[]] = [[], []];
    const m = 44;
    face.forEach(([[low, high], [w0, w1], r, z], i) => {
      for (let j = 0; j < m; j++) {
        const a = (j / m) * Math.PI * 2;
        const [c, s] = [Math.cos(a), Math.sin(a)];
        const w = s > 0 ? w1 : w0;
        at.push(Math.sign(c) * (w - r) * Math.min(1, Math.abs(c) * 2.4) + c * r, (low + high) / 2 + Math.sign(s) * ((high - low) / 2 - r) * Math.min(1, Math.abs(s) * 2.4) + s * r, z);
        if (i === 0) continue;
        const [p, q, u, v] = [(i - 1) * m + j, (i - 1) * m + ((j + 1) % m), i * m + j, i * m + ((j + 1) % m)];
        list.push(p, u, q, q, u, v);
      }
    });
    const end = at.length / 3;
    at.push(0, 0.0125, -0.0752);
    for (let j = 0; j < m; j++) list.push(end - m + j, end, end - m + ((j + 1) % m));
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
    g.setIndex(list);
    g.computeVertexNormals();
    kit.add("white", plain(g.toNonIndexed()));
  }
  for (const y of [0.0345, -0.0095]) for (let i = 0; i < 10; i++) kit.add("dark", slab(0.0018, 0.0034, 0.004, (i - 4.5) * 0.0028, y, -0.0712, 0.0005));
  for (let i = 0; i < 4; i++) kit.add("green", slab(0.0012, 0.0078, 0.0009, 0.02 - i * 0.007, 0.0135, -0.0751, 0.0003));
  kit.add("dark", bar(0.0064, 0.0009, -0.0142, 0.0135, -0.0751, 34));
  kit.add("metal", bar(0.0056, 0.0014, -0.0142, 0.0135, -0.0753, 34));

  // Eyes in its flanks that see by infrared.
  for (const s of [-1, 1]) {
    const y = -0.0098;
    const tilt = Math.atan2(flank(y + 0.003, 0.004) - flank(y - 0.003, 0.004), 0.006);
    const set = (g: G, z: number, proud: number) => g.rotateY((s * Math.PI) / 2).rotateZ(-s * tilt).translate(s * (flank(y, z) + proud), y, z);
    for (const [r, thick, finish] of [[0.0058, 0.0024, "dark"], [0.0051, 0.003, "glass"]] as const) {
      kit.add(finish, set(bar(r, thick, 0, 0, 0, 30), 0.0201, 0.0002));
      const pill = new THREE.Shape();
      pill.absarc(0.0105, 0, r, -Math.PI / 2, Math.PI / 2, false);
      pill.absarc(-0.0105, 0, r, Math.PI / 2, Math.PI * 1.5, false);
      kit.add(finish, set(plain(new THREE.ExtrudeGeometry(pill, { depth: thick, bevelEnabled: false, curveSegments: 14 })), -0.0135, -0.0019));
    }
  }

  await breathe();
  // The tray under its belly: the grille of its fan, two cameras that watch the ground and two sounders.
  kit.add("white", tray([[-0.022, 1.02], [-0.031, 1], [-0.036, 0.97], [-0.0415, 0.84], [-0.0441, 0.76], [-0.0446, 0.7]]));
  kit.add("grille", slab(0.058, 0.0008, 0.062, 0, -0.0447, -0.013, 0.0003));
  holes(kit, -0.04525);
  for (const s of [-1, 1]) {
    kit.add("dark", post([[0, 0], [0.0091, 0], [0.0091, 0.0024], [0.0078, 0.003], [0, 0.003]], 34).rotateX(Math.PI).translate(s * 0.0124, -0.0438, -0.0375));
    kit.add("lens", post([[0.0072, 0], [0.005, 0.0011], [0, 0.0016]], 34).rotateX(Math.PI).translate(s * 0.0124, -0.0466, -0.0375));
    kit.add("metal", post([[0, 0], [0.0036, 0], [0.0036, 0.0008], [0, 0.0008]], 24).rotateX(Math.PI).translate(s * 0.0315, -0.0445, -0.0385));
  }

  for (const [sx, sz, way] of ROTORS) {
    await breathe();
    // The pod's lamp, seen from below: red ahead and green behind.
    kit.add("dark", post([[0.0122, 0], [0.0126, 0.0016], [0, 0.002]], 36).rotateX(Math.PI).translate(sx * ARM, -0.0085, sz * ARM));
    kit.add(sz > 0 ? "red" : "green", post([[0.0104, 0], [0.0078, 0.0016], [0, 0.0022]], 32).rotateX(Math.PI).translate(sx * ARM, -0.0101, sz * ARM));
    // Two slots under the arm let the heat of the motor's drive out.
    for (const [x, z, turn] of [[0.0849, 0.0923, 0.9], [0.0923, 0.0849, 0.67]] as const) {
      const y = skin(x, z, false);
      kit.add("dark", slab(0.0036, 0.0022, 0.021, 0, 0, 0, 0.001).rotateX(0.2).rotateY(turn * sx * (sz > 0 ? 1 : -1) + (sz > 0 ? 0 : 0)).translate(sx * x, y, sz * z));
    }
    // The motor leans about its arm: its foot, the windings that show between, the bell and the lock of the propeller.
    const lean = new THREE.Quaternion().setFromUnitVectors(new THREE.Vector3(0, 1, 0), axis(sx, sz, way));
    const set = (g: G) => g.applyQuaternion(lean).translate(sx * ARM, 0.0055, sz * ARM);
    kit.add("white", set(post([[0, -0.002], [0.0172, -0.002], [0.0172, 0.0006], [0.0152, 0.0018], [0, 0.0018]], 44)));
    for (let i = 0; i < 12; i++) kit.add("copper", set(slab(0.004, 0.0056, 0.0034, 0.0107, 0.0046, 0, 0.0007).rotateY((i / 12) * Math.PI * 2)));
    for (const y of [0.0026, 0.0045, 0.0064]) kit.add("dark", set(post([[0.0104, y - 0.0006], [0.0142, y - 0.0006], [0.0142, y + 0.0006], [0.0104, y + 0.0006]], 40)));
  }

  // Two hoops for legs, each one bar from shell to shell, with soft feet and a camera at each root.
  for (const s of [-1, 1]) {
    await breathe();
    const down = [
      [0.061, -0.013, 0.0635, 0.021, 0.02], [0.0625, -0.0225, 0.0655, 0.0185, 0.0175], [0.067, -0.038, 0.0698, 0.0132, 0.0136],
      [0.0715, -0.0607, 0.0731, 0.0098, 0.011], [0.0742, -0.09, 0.0758, 0.009, 0.0098], [0.075, -0.112, 0.0773, 0.009, 0.0094],
      [0.075, -0.1215, 0.0752, 0.009, 0.0092], [0.075, -0.1268, 0.07, 0.009, 0.0088], [0.075, -0.1284, 0.0615, 0.009, 0.0085],
    ] as const;
    const hoop = [...down, [0.075, -0.1284, 0.03, 0.009, 0.0085], [0.075, -0.1284, 0, 0.009, 0.0085], [0.075, -0.1284, -0.03, 0.009, 0.0085], ...down.toReversed().map(([x, y, z, w, d]) => [x, y, -z, w, d] as const)] as const;
    kit.add("shell", sweep(hoop.map(([x, y, z, w, d]) => [s * x, y, z, w, d] as const), 150));
    kit.add("dark", slab(0.0052, 0.0022, 0.132, s * 0.075, -0.1331, 0, 0.0009));
    for (const z of [-1, 1]) {
      kit.add("dark", bar(0.0042, 0.003, s * 0.0655, -0.0372, z * 0.0757, 26));
      kit.add("lens", bar(0.0034, 0.0036, s * 0.0655, -0.0372, z * 0.0758, 26));
    }
  }

  await breathe();
  // The gimbal hangs by its yaw motor; an arm reaches back and down to the motor that rolls it.
  const Z = 0.0268;
  kit.add("dark", post([[0, -0.0474], [0.0133, -0.0474], [0.0133, -0.0436], [0, -0.0436]], 40).translate(0, 0, Z));
  kit.add("metal", post([[0, -0.0592], [0.012, -0.0592], [0.0124, -0.0588], [0.0124, -0.0518], [0.0147, -0.0514], [0.0147, -0.0444], [0.0143, -0.0438], [0, -0.0438]], 52).translate(0, 0, Z));
  kit.add("metal", sweep([[0, -0.0478, 0.014, 0.0205, 0.006], [0, -0.0478, 0.0075, 0.0205, 0.006], [0, -0.0496, 0.0015, 0.0205, 0.006], [0, -0.0555, -0.0008, 0.0205, 0.006], [0, -0.062, -0.0008, 0.0205, 0.006]], 26));
  kit.add("metal", slab(0.021, 0.034, 0.015, 0, -0.0762, -0.0053, 0.0016), bar(0.0105, 0.015, 0, EYE[1], -0.0053, 36));
  for (const [x, y] of [[-0.0078, -0.0632], [0.0078, -0.0632], [-0.0078, EYE[1]], [0.0078, EYE[1]]] as const) kit.add("dark", bar(0.0013, 0.0012, x, y, -0.0129, 10));
  const group = new THREE.Group();
  const hull = kit.build(paint);
  hull.position.set(-MIDDLE[0], -MIDDLE[1], -MIDDLE[2]);
  group.add(hull);

  await breathe();
  // What rolls: a yoke round to a motor on each side. What nods between them: the camera.
  const yoke = new Kit<Finish>();
  yoke.add("dark", bar(0.011, 0.0074, 0, 0, 0.004, 40));
  for (const s of [-1, 1]) {
    const bend = [[0.004, 0, 0.0052, 0.004, 0.009], [0.016, 0, 0.0052, 0.004, 0.009], [0.0262, 0, 0.008, 0.004, 0.009], [0.0338, 0, 0.0205, 0.004, 0.009], [0.0345, 0, 0.03, 0.004, 0.009], [0.0345, 0, 0.0365, 0.004, 0.009]] as const;
    // Swept lying down and stood up, so that its section keeps its long side upright.
    yoke.add("metal", sweep(bend.map(([x, , z, w, d]) => [0, z, x, d, w] as const), 34).applyMatrix4(new THREE.Matrix4().set(0, 0, s, 0, -s, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1)));
    const [from, to] = s > 0 ? [0.0225, 0.0328] : [0.0245, 0.041];
    yoke.add("metal", bar(0.0111, to - from, 0, 0, 0, 44).rotateY(Math.PI / 2).translate((s * (from + to)) / 2, 0, EYE[2]));
    yoke.add("dark", bar(0.0113, 0.0012, 0, 0, 0, 44).rotateY(Math.PI / 2).translate(s * (from + 0.003), 0, EYE[2]));
    yoke.add("dark", bar(0.0016, 0.0008, 0, 0, 0, 12).rotateY(Math.PI / 2).translate(s * (to + 0.0002), 0, EYE[2]));
  }
  const rolls = yoke.build(paint);
  rolls.position.set(0, EYE[1], 0);
  hull.add(rolls);
  const camera = new Kit<Finish>();
  camera.add("metal", slab(0.047, 0.038, 0.0216, 0, 0, -0.0036, 0.0034));
  camera.add("metal", turned([[0, 0.0066], [0.0173, 0.0066], [0.0173, 0.0282], [0.0154, 0.0304], [0.0137, 0.0304], [0.0134, 0.0288], [0, 0.0286]], 64));
  camera.add("dark", turned([[0.0134, 0.0289], [0.0118, 0.0278], [0.0104, 0.0272], [0.0088, 0.0268], [0.0086, 0.026]], 56), turned([[0.0174, 0.0219], [0.01755, 0.0222], [0.0174, 0.0225]], 64));
  camera.add("lens", turned([[0.0088, 0.0262], [0.006, 0.0273], [0.003, 0.0279], [0, 0.0281]], 44));
  for (const x of [-0.0194, 0.0194]) for (const y of [-0.015, 0.015]) camera.add("dark", bar(0.0014, 0.0008, x, y, -0.0146, 10));
  const eye = camera.build(paint);
  eye.position.z = EYE[2];
  rolls.add(eye);

  await breathe();
  // Bell, hub and two blades of each rotor. Several copies stand for one that turns while a picture is shown.
  const rotors = ROTORS.map(([sx, sz, way]) => {
    const mount = new THREE.Group();
    mount.quaternion.setFromUnitVectors(new THREE.Vector3(0, 1, 0), axis(sx, sz, way));
    mount.position.set(sx * ARM, 0.0055, sz * ARM);
    hull.add(mount);
    const spin = new Kit<Finish>();
    spin.add("metal", post([[0.0128, 0.0078], [0.0146, 0.0078], [0.0143, 0.0236], [0.0136, 0.0256], [0.0062, 0.026], [0, 0.026]], 48));
    spin.add("dark", post([[0.01468, 0.0098], [0.0147, 0.0104]], 48), post([[0.0145, 0.0232], [0.01452, 0.0236]], 48));
    // Three sprung pins and a bayonet hold the propeller on.
    for (let i = 0; i < 3; i++) spin.add("dark", post([[0, 0.026], [0.0016, 0.026], [0.0016, 0.0292], [0, 0.0292]], 10).translate(0.0072, 0, 0).rotateY((i / 3) * Math.PI * 2));
    const bell = spin.build(paint);
    mount.add(bell);
    const cap = new Kit<Finish>();
    cap.add("white", post([[0.0082, 0.0288], [0.0101, 0.0294], [0.0104, 0.035], [0.0098, 0.0384], [0.0076, 0.0425], [0.004, 0.0448], [0, 0.0455]], 40));
    cap.add(way > 0 ? "dark" : "metal", post([[0.01046, 0.0338], [0.0105, 0.0352], [0.0102, 0.0362]], 40));
    bell.add(cap.build(paint));
    const wing = new THREE.InstancedMesh(blade(way), new THREE.MeshPhysicalMaterial({ color: "#e4e4e1", roughness: 0.42, clearcoat: 0.3, transparent: true, opacity: 1, depthWrite: false, side: THREE.DoubleSide }), GHOSTS * 2);
    wing.frustumCulled = false;
    wing.position.y = DISC - 0.0055;
    mount.add(wing);
    return { bell, wing, way };
  });
  const m = new THREE.Matrix4();
  const [down, back] = [new THREE.Vector3(), new THREE.Quaternion()];
  return {
    group,
    pose(at, turn, spins) {
      group.position.copy(at);
      group.quaternion.copy(turn);
      // The gimbal keeps the camera looking straight down while the craft leans.
      down.set(0, -1, 0).applyQuaternion(back.copy(turn).invert());
      rolls.rotation.z = Math.atan2(down.x, -down.y);
      eye.rotation.x = Math.acos(Math.min(1, Math.max(-1, down.z)));
      rotors.forEach(({ bell, wing, way }, i) => {
        const [angle, rate] = spins[i]!;
        bell.rotation.y = angle;
        // From half a turn on, the two blades pass everywhere: a disc, which looks the same from any starting angle.
        const sweep = Math.min(rate * PICTURE, Math.PI);
        const from = sweep < Math.PI ? angle : 0;
        for (let k = 0; k < GHOSTS; k++) {
          for (const half of [0, 1]) wing.setMatrixAt(k * 2 + half, m.makeRotationY(from + (way * sweep * k) / GHOSTS + half * Math.PI));
        }
        wing.instanceMatrix.needsUpdate = true;
        const material = wing.material as THREE.MeshPhysicalMaterial;
        material.opacity = 1 - 0.9 * (sweep / Math.PI) ** 0.5;
      });
    },
  };
}
/** Where a rotor points: up, and a little along its own way round the craft, as the physics has it. */
function axis(sx: number, sz: number, way: number) {
  const s = (way * Math.sin(CANT)) / Math.SQRT2;
  return new THREE.Vector3(s * sz, Math.cos(CANT), -s * sx);
}
