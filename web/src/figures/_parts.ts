/**
 * Machine parts at their real sizes, in metres: rolled sections, bolts, sheaves, bearings, gears,
 * springs, rollers, belts, motors and walkways. Each returns plain geometry; a Yard collects them by
 * finish and turns them into as few meshes as it can.
 */
import * as THREE from "three";
import { mergeGeometries } from "three/examples/jsm/utils/BufferGeometryUtils.js";

export type G = THREE.BufferGeometry;
type P2 = readonly [number, number];
const { PI } = Math;

/**
 * Normals that run smoothly over bends of less than `bend` and leave sharper ones as edges. The same
 * numbers as three's `toCreasedNormals`, which names each place with a string and takes far longer.
 */
export function creased(g: G, bend: number): G {
  const out = g.index ? g.toNonIndexed() : g;
  const at = out.getAttribute("position").array;
  const n = at.length / 3;
  const least = Math.cos(bend);
  const flat = new Float64Array(n);
  for (let i = 0; i < n * 3; i += 9) {
    const [bx, by, bz] = [at[i + 3]!, at[i + 4]!, at[i + 5]!];
    const [px, py, pz] = [at[i + 6]! - bx, at[i + 7]! - by, at[i + 8]! - bz];
    const [qx, qy, qz] = [at[i]! - bx, at[i + 1]! - by, at[i + 2]! - bz];
    const [x, y, z] = [py * qz - pz * qy, pz * qx - px * qz, px * qy - py * qx];
    const k = 1 / (Math.sqrt(x * x + y * y + z * z) || 1);
    flat[i / 3] = x * k;
    flat[i / 3 + 1] = y * k;
    flat[i / 3 + 2] = z * k;
  }
  // Corners that share a centimetre share a place: each gets its place's number, found by hashing.
  const grid = (1 + 1e-10) * 1e2;
  let size = 16;
  while (size < n * 2) size *= 2;
  const table = new Int32Array(size).fill(-1);
  const spots = new Int32Array(n * 3);
  const place = new Int32Array(n);
  const many = new Int32Array(n + 1);
  let places = 0;
  for (let v = 0; v < n; v++) {
    const [x, y, z] = [~~(at[v * 3]! * grid), ~~(at[v * 3 + 1]! * grid), ~~(at[v * 3 + 2]! * grid)];
    let h = (Math.imul(x, 73856093) ^ Math.imul(y, 19349663) ^ Math.imul(z, 83492791)) & (size - 1);
    for (;;) {
      const p = table[h]!;
      if (p < 0) {
        spots[places * 3] = x;
        spots[places * 3 + 1] = y;
        spots[places * 3 + 2] = z;
        table[h] = place[v] = places++;
        break;
      }
      if (spots[p * 3] === x && spots[p * 3 + 1] === y && spots[p * 3 + 2] === z) {
        place[v] = p;
        break;
      }
      h = (h + 1) & (size - 1);
    }
    many[place[v]! + 1]!++;
  }
  // The faces that meet at each place, in the order they come.
  for (let p = 0; p < places; p++) many[p + 1]! += many[p]!;
  const next = many.slice();
  const faces = new Int32Array(n);
  for (let v = 0; v < n; v++) faces[next[place[v]!]!++] = Math.floor(v / 3) * 3;
  const normal = new Float32Array(n * 3);
  for (let v = 0; v < n; v++) {
    const f = Math.floor(v / 3) * 3;
    const [a, b, c] = [flat[f]!, flat[f + 1]!, flat[f + 2]!];
    let [x, y, z] = [0, 0, 0];
    for (let i = many[place[v]!]!; i < many[place[v]! + 1]!; i++) {
      const o = faces[i]!;
      if (!(a * flat[o]! + b * flat[o + 1]! + c * flat[o + 2]! > least)) continue;
      x += flat[o]!;
      y += flat[o + 1]!;
      z += flat[o + 2]!;
    }
    const k = 1 / (Math.sqrt(x * x + y * y + z * z) || 1);
    normal[v * 3] = x * k;
    normal[v * 3 + 1] = y * k;
    normal[v * 3 + 2] = z * k;
  }
  out.setAttribute("normal", new THREE.BufferAttribute(normal, 3));
  return out;
}

/** Parts that come up again and again, such as bolts and bearings, are worked out once and copied. */
const stock = new Map<string, G>();
function again(name: string, sizes: readonly unknown[], make: () => G): G {
  const key = `${name} ${sizes.join()}`;
  let g = stock.get(key);
  if (!g) stock.set(key, (g = make()));
  return new THREE.BufferGeometry().copy(g);
}
/** Only position and normal, unindexed, so any two parts can be merged. */
export function plain(g: G): G {
  const out = g.index ? g.toNonIndexed() : g;
  for (const name of Object.keys(out.attributes)) if (name !== "position" && name !== "normal") out.deleteAttribute(name);
  return out;
}
export const join = (parts: G[]): G => mergeGeometries(parts.map(plain))!;
export const move = (g: G, x: number, y: number, z: number) => g.translate(x, y, z);
export const spin = (g: G, x: number, y = 0, z = 0) => g.rotateX(x).rotateY(y).rotateZ(z);

/** A block with broken edges, as plate and castings have. */
export function slab(w: number, h: number, d: number, x = 0, y = 0, z = 0, edge = 0.006): G {
  const e = Math.min(edge, w * 0.2, h * 0.2, d * 0.2);
  const s = new THREE.Shape();
  const [a, b] = [w / 2 - e, h / 2 - e];
  s.moveTo(-a, -b).lineTo(a, -b).lineTo(a, b).lineTo(-a, b).closePath();
  const g = new THREE.ExtrudeGeometry(s, { depth: d - 2 * e, bevelEnabled: true, bevelThickness: e, bevelSize: e, bevelSegments: 1, steps: 1 });
  return plain(g).translate(x, y, z - d / 2 + e);
}
/** Plate cut to an outline in the xy plane, centred on z, with round holes. */
export function plate(outline: readonly P2[], thick: number, z = 0, holes: readonly [number, number, number][] = [], edge = 0.004): G {
  const s = new THREE.Shape(outline.map(([x, y]) => new THREE.Vector2(x, y)));
  for (const [x, y, r] of holes) s.holes.push(new THREE.Path().absarc(x, y, r, 0, PI * 2, true));
  const e = Math.min(edge, thick * 0.25);
  const g = new THREE.ExtrudeGeometry(s, { depth: thick - 2 * e, bevelEnabled: e > 0, bevelThickness: e, bevelSize: e, bevelOffset: -e, bevelSegments: 1, curveSegments: 28 });
  return plain(g).translate(0, 0, z - thick / 2 + e);
}
/** Round bar or pipe along z. */
export const bar = (r: number, long: number, x = 0, y = 0, z = 0, sides = 20): G => plain(creased(new THREE.CylinderGeometry(r, r, long, sides).rotateX(PI / 2), 0.7)).translate(x, y, z);
/** A solid of revolution about z from (radius, z) pairs. */
export function turned(profile: readonly P2[], sides = 48): G {
  // The skin faces out when the profile runs counterclockwise, so it is turned round if it does not.
  const area = profile.reduce((sum, [r, z], i) => sum + r * profile[(i + 1) % profile.length]![1] - profile[(i + 1) % profile.length]![0] * z, 0);
  const line = area < 0 ? [...profile].reverse() : profile;
  return plain(creased(new THREE.LatheGeometry(line.map(([r, z]) => new THREE.Vector2(r, z)), sides).rotateX(PI / 2), 0.5));
}

/** Rolled section from one point to another: an I-beam, a channel or an angle, by its depth. */
export function beam(from: readonly number[], to: readonly number[], deep = 0.2, kind: "I" | "C" | "L" | "box" = "I", roll = 0): G {
  const [a, b] = [new THREE.Vector3(...(from as [number, number, number])), new THREE.Vector3(...(to as [number, number, number]))];
  const long = a.distanceTo(b);
  const [w, web, flange] = [deep * (kind === "I" ? 0.62 : 0.42), deep * 0.045 + 0.003, deep * 0.065 + 0.003];
  const [h, k] = [deep / 2, w / 2];
  const p: Record<typeof kind, P2[]> = {
    I: [[-k, -h], [k, -h], [k, -h + flange], [web, -h + flange], [web, h - flange], [k, h - flange], [k, h], [-k, h], [-k, h - flange], [-web, h - flange], [-web, -h + flange], [-k, -h + flange]],
    C: [[-k, -h], [k, -h], [k, -h + flange], [-k + web * 1.6, -h + flange], [-k + web * 1.6, h - flange], [k, h - flange], [k, h], [-k, h]],
    L: [[-h, -h], [h, -h], [h, -h + flange], [-h + flange, -h + flange], [-h + flange, h], [-h, h]],
    box: [[-k, -h], [k, -h], [k, h], [-k, h]],
  };
  const g = plain(new THREE.ExtrudeGeometry(new THREE.Shape(p[kind].map(([x, y]) => new THREE.Vector2(x, y))), { depth: long, bevelEnabled: false }));
  const along = b.clone().sub(a).normalize();
  const up = Math.abs(along.y) > 0.98 ? new THREE.Vector3(1, 0, 0) : new THREE.Vector3(0, 1, 0);
  const side = new THREE.Vector3().crossVectors(up, along).normalize();
  const m = new THREE.Matrix4().makeBasis(side, new THREE.Vector3().crossVectors(along, side), along).setPosition(a);
  if (roll) g.rotateZ(roll);
  return g.applyMatrix4(m);
}

/** Hex bolt head with its washer and the end of its thread, standing out along +z. `m` is its size. */
export function bolt(m: number, x = 0, y = 0, z = 0, sides = 6): G {
  return again("bolt", [m, sides], () => {
    const head = new THREE.CylinderGeometry(m * 0.9, m * 0.9, m * 0.65, sides).rotateX(PI / 2).translate(0, 0, m * 0.5);
    const washer = new THREE.CylinderGeometry(m * 1.25, m * 1.25, m * 0.17, 14).rotateX(PI / 2).translate(0, 0, m * 0.085);
    const end = new THREE.CylinderGeometry(m * 0.5, m * 0.42, m * 0.35, 10).rotateX(PI / 2).translate(0, 0, m * 0.98);
    return join([creased(head, 0.4), washer, end]);
  }).translate(x, y, z);
}
export const bolts = (m: number, at: readonly P2[], z: number, face = 1): G[] => at.map(([x, y]) => (face > 0 ? bolt(m, x, y, z) : bolt(m).rotateY(PI).translate(x, y, z)));
export const ring = (r: number, n: number, x = 0, y = 0, turn = 0): P2[] => Array.from({ length: n }, (_, i) => [x + r * Math.cos(turn + (i / n) * PI * 2), y + r * Math.sin(turn + (i / n) * PI * 2)] as const);

/** V-belt sheave about z: `grooves` cut for the belt section, a web with holes, a hub and its bushing. */
export function sheave(r: number, grooves: number, bore: number, pitch = 0.0255): G {
  const w = grooves * pitch + 0.012;
  const deep = Math.min(0.024, r * 0.24);
  const rim = Math.max(r * 0.84, r - 0.07);
  const p: P2[] = [];
  p.push([rim, -w / 2], [r, -w / 2]);
  for (let i = 0; i < grooves; i++) {
    const z = -w / 2 + 0.006 + pitch * (i + 0.5);
    p.push([r, z - 0.0105], [r - deep, z - 0.0055], [r - deep, z + 0.0055], [r, z + 0.0105]);
  }
  p.push([r, w / 2], [rim, w / 2]);
  if (r < 0.2) {
    p.push([bore, w / 2 + 0.01], [bore, -w / 2 - 0.01], [rim, -w / 2]);
    return turned(p, 40);
  }
  p.push([rim, -w / 2]);
  const web: G = plate(ring(rim + 0.004, 56), 0.026, 0, ring((rim + bore * 2.2) / 2, 6).map(([x, y]) => [x, y, (rim - bore * 2.2) * 0.3] as [number, number, number]));
  return join([turned(p, 72), web, hub(bore, w * 0.95)]);
}
/** Hub with a taper bushing, its screws and the key that carries the torque. */
export function hub(bore: number, long: number): G {
  const R = bore * 2.1;
  return again("hub", [bore, long], () =>
    join([
      turned([[bore, -long / 2], [R, -long / 2], [R, long / 2 - 0.004], [R - 0.006, long / 2], [bore * 1.62, long / 2], [bore * 1.62, long / 2 + 0.006], [bore, long / 2 + 0.006], [bore, -long / 2]], 40),
      ...bolts(bore * 0.17, ring(bore * 1.33, 3), long / 2 + 0.004),
      slab(bore * 0.5, bore * 0.24, long + 0.014, 0, bore * 1.02, 0, 0.001),
    ]),
  );
}
/** Flywheel of a crusher: heavy rim, spokes, hub. Grooves on the rim make it the driven sheave. */
export function flywheel(r: number, wide: number, bore: number, grooves: number, weight: boolean): G {
  const inner = r * 0.79;
  const p: P2[] = [[inner, -wide / 2], [r - 0.012, -wide / 2], [r, -wide / 2 + 0.012]];
  if (grooves) {
    const pitch = 0.037;
    const start = -(grooves * pitch) / 2;
    for (let i = 0; i < grooves; i++) {
      const z = start + pitch * (i + 0.5);
      p.push([r, z - 0.0145], [r - 0.034, z - 0.0085], [r - 0.034, z + 0.0085], [r, z + 0.0145]);
    }
  }
  p.push([r, wide / 2 - 0.012], [r - 0.012, wide / 2], [inner, wide / 2], [inner - 0.02, wide / 4], [inner - 0.02, -wide / 4], [inner, -wide / 2]);
  const parts = [turned(p, 96), hub(bore, wide * 0.92)];
  const spokes = 6;
  for (let i = 0; i < spokes; i++) {
    const a = (i / spokes) * PI * 2;
    const long = inner - bore * 1.9;
    // Tapered oval arm.
    const arm = new THREE.CylinderGeometry(0.075, 0.1, long, 16, 1).scale(1, 1, 0.55).translate(0, bore * 1.9 + long / 2 - 0.01, 0).rotateZ(a);
    parts.push(arm);
  }
  if (weight) {
    // Counterweight cast into one side of the rim, opposite the eccentric.
    const s = new THREE.Shape().absarc(0, 0, inner + 0.005, -0.62, 0.62, false).lineTo(0.52 * inner, 0.36 * inner).absarc(0, 0, 0.63 * inner, 0.6, -0.6, true).closePath();
    parts.push(new THREE.ExtrudeGeometry(s, { depth: wide * 0.62, bevelEnabled: true, bevelSize: 0.008, bevelThickness: 0.008, bevelSegments: 1, curveSegments: 20 }).translate(0, 0, -wide * 0.31));
  }
  return join(parts);
}
/** V-belts around two sheaves in the xy plane, as one closed loop for each groove. */
export function vbelts(a: P2, ra: number, b: P2, rb: number, count: number, pitch: number, z: number): G {
  const [dx, dy] = [b[0] - a[0], b[1] - a[1]];
  const gap = Math.hypot(dx, dy);
  const base = Math.atan2(dy, dx);
  const open = Math.acos((ra - rb) / gap);
  const path: P2[] = [];
  const arc = (c: P2, r: number, from: number, to: number) => {
    for (let i = 0; i <= 26; i++) {
      const t = from + ((to - from) * i) / 26;
      path.push([c[0] + r * Math.cos(t), c[1] + r * Math.sin(t)]);
    }
  };
  arc(a, ra, base + open, base + 2 * PI - open);
  arc(b, rb, base - open, base + open);
  const parts: G[] = [];
  const [top, foot, deep] = [pitch * 0.4, pitch * 0.24, pitch * 0.5];
  for (let k = 0; k < count; k++) {
    const mid = z + (k - (count - 1) / 2) * pitch;
    const at: number[] = [];
    const n = path.length;
    const corner = (i: number, c: number) => {
      const [p, q] = [path[(i + n - 1) % n]!, path[(i + 1) % n]!];
      const l = Math.hypot(q[0] - p[0], q[1] - p[1]) || 1;
      const [nx, ny] = [(q[1] - p[1]) / l, -(q[0] - p[0]) / l];
      const [x, y] = path[i % n]!;
      const out = c < 2 ? 0.002 : -deep;
      return [x + nx * out, y + ny * out, mid + [-top, top, foot, -foot][c]!];
    };
    for (let i = 0; i < n; i++) {
      for (let c = 0; c < 4; c++) {
        const [p, q, r, s] = [corner(i, c), corner(i + 1, c), corner(i + 1, (c + 1) % 4), corner(i, (c + 1) % 4)];
        at.push(...p, ...r, ...q, ...p, ...s, ...r);
      }
    }
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
    g.computeVertexNormals();
    parts.push(g);
  }
  return join(parts);
}

/** Split plummer block about z with its cap bolts and end covers. `r` is the shaft's radius. */
export function pillow(r: number, wide: number, foot = true): G {
  return again("pillow", [r, wide, foot], () => bearing(r, wide, foot));
}
function bearing(r: number, wide: number, foot: boolean): G {
  const R = r * 2.05;
  const outline: P2[] = [];
  if (foot) outline.push([-R * 1.75, -R * 1.12], [R * 1.75, -R * 1.12], [R * 1.75, -R * 0.82], [R * 1.05, -R * 0.62]);
  for (let i = 0; i <= 22; i++) outline.push([R * Math.cos((foot ? -0.15 : 0) + (i / 22) * (foot ? PI + 0.3 : 2 * PI)), R * Math.sin((foot ? -0.15 : 0) + (i / 22) * (foot ? PI + 0.3 : 2 * PI))]);
  if (foot) outline.push([-R * 1.05, -R * 0.62], [-R * 1.75, -R * 0.82]);
  const parts: G[] = [plate(outline, wide, 0, [], 0.008)];
  for (const s of [-1, 1]) {
    parts.push(turned([[r, 0], [R * 0.84, 0], [R * 0.84, 0.014], [R * 0.6, 0.026], [r, 0.026], [r, 0]], 40).translate(0, 0, s > 0 ? wide / 2 : -wide / 2 - 0.026));
    parts.push(...bolts(r * 0.13, ring(R * 0.72, 6, 0, 0, 0.3), (s * wide) / 2 + s * 0.012, s));
  }
  if (foot) for (const s of [-1, 1]) parts.push(bolt(r * 0.3).rotateX(-PI / 2).translate(s * R * 1.42, -R * 0.86, 0), bolt(r * 0.24).rotateX(-PI / 2).translate(s * R * 0.92, R * 0.2, 0));
  return join(parts);
}

/** A gear from its computed outline: rim, web with holes, hub, bore and key. */
export function gear(outline: ArrayLike<number>, face: number, root: number, bore: number): G {
  const pts: P2[] = [];
  for (let i = 0; i < outline.length; i += 2) pts.push([outline[i]!, outline[i + 1]!]);
  const inner = Math.max(bore * 1.5, root - Math.max(0.02, root * 0.14));
  if (inner < bore * 2.6) return join([plate(pts, face, 0, [[0, 0, bore]], 0.0012), slab(bore * 0.5, bore * 0.24, face, 0, bore * 1.02)]);
  const s = new THREE.Shape(pts.map(([x, y]) => new THREE.Vector2(x, y)));
  s.holes.push(new THREE.Path().absarc(0, 0, inner, 0, PI * 2, true));
  const rim = new THREE.ExtrudeGeometry(s, { depth: face - 0.0024, bevelEnabled: true, bevelThickness: 0.0012, bevelSize: 0.0012, bevelOffset: -0.0012, bevelSegments: 1, curveSegments: 48 }).translate(0, 0, -face / 2 + 0.0012);
  const lots = inner > bore * 4 ? 6 : 5;
  const mid = (inner + bore * 2.2) / 2;
  return join([rim, plate(ring(inner + 0.002, 64), face * 0.36, 0, ring(mid, lots).map(([x, y]) => [x, y, (inner - bore * 2.2) * 0.3] as [number, number, number])), hub(bore, face * 1.12)]);
}

/** Coil spring standing on y = 0, wound from wire, with closed ends, at a height it can be scaled to. */
export function coil(wire: number, mean: number, turns: number, height: number): G {
  class Helix extends THREE.Curve<THREE.Vector3> {
    constructor() {
      super();
    }
    override getPoint(t: number, out = new THREE.Vector3()) {
      const total = turns + 1.6;
      const a = t * total * PI * 2;
      // The end turns lie flat.
      const u = Math.min(1, Math.max(0, (t * total - 0.8) / turns));
      const y = wire / 2 + Math.min(t * total, 0.8) * wire * 0.6 + u * (height - 2 * wire - 0.96 * wire) + Math.max(0, t * total - turns - 0.8) * wire * 0.6;
      return out.set((mean / 2) * Math.cos(a), y, (mean / 2) * Math.sin(a));
    }
  }
  return plain(new THREE.TubeGeometry(new Helix(), Math.round(turns * 26), wire / 2, 10));
}

/** Cooling-finned induction motor along z, standing on its feet, its shaft toward +z. */
export function motor(r: number, long: number): G {
  const parts: G[] = [bar(r * 0.86, long * 0.74, 0, 0, 0, 40)];
  for (let i = 0; i < 44; i++) {
    const a = (i / 44) * PI * 2;
    if (Math.sin(a) < -0.72) continue;
    parts.push(new THREE.BoxGeometry(r * 0.15, 0.006, long * 0.68).translate(r * 0.92, 0, 0).rotateZ(a));
  }
  // End bells, fan cowl and terminal box.
  for (const s of [-1, 1]) parts.push(turned([[0, 0], [r * 0.95, 0], [r * 0.95, 0.03], [r * 0.7, 0.075], [r * 0.24, 0.09], [0, 0.09]], 40).rotateX(s > 0 ? 0 : PI).translate(0, 0, s * long * 0.36));
  parts.push(turned([[0, 0], [r * 0.9, 0], [r * 0.98, -0.02], [r * 0.98, -long * 0.18], [r * 0.9, -long * 0.18]], 40).translate(0, 0, -long * 0.4 + 0.0));
  for (let i = 0; i < 4; i++) parts.push(new THREE.TorusGeometry(r * (0.2 + i * 0.18), 0.004, 5, 30).translate(0, 0, -long * 0.585));
  parts.push(slab(r * 0.75, r * 0.5, r * 0.8, 0, r * 1.18, long * 0.04), ...bolts(0.008, [[-r * 0.3, r * 1.34], [r * 0.3, r * 1.34], [-r * 0.3, r * 1.02], [r * 0.3, r * 1.02]], long * 0.04 + r * 0.4));
  for (const x of [-1, 1]) for (const z of [-1, 1]) parts.push(slab(r * 0.42, r * 0.16, r * 0.4, x * r * 0.86, -r * 1.06, z * long * 0.24), bolt(0.014).rotateX(-PI / 2).translate(x * r * 0.95, -r * 0.98, z * long * 0.24));
  parts.push(slab(r * 0.24, r * 0.6, long * 0.56, -r * 0.6, -r * 0.8, 0), slab(r * 0.24, r * 0.6, long * 0.56, r * 0.6, -r * 0.8, 0), bar(r * 0.17, long * 0.24, 0, 0, long * 0.52));
  return join(parts);
}

/** Idler roll along z: shell, end caps and the flats of its shaft. */
export const roll = (r: number, long: number): G =>
  again("roll", [r, long], () => join([turned([[0.012, -long / 2], [r * 0.82, -long / 2], [r, -long / 2 + 0.008], [r, long / 2 - 0.008], [r * 0.82, long / 2], [0.012, long / 2]], 22), bar(0.011, long + 0.05, 0, 0, 0, 8)]));

/** Handrail with a mid rail and a toe board along a line of floor points. */
export function rail(points: readonly (readonly [number, number, number])[]): G {
  const parts: G[] = [];
  const pipe = (a: THREE.Vector3, b: THREE.Vector3, r: number) => {
    const long = a.distanceTo(b);
    const g = new THREE.CylinderGeometry(r, r, long, 10).translate(0, long / 2, 0);
    return g.applyQuaternion(new THREE.Quaternion().setFromUnitVectors(new THREE.Vector3(0, 1, 0), b.clone().sub(a).normalize())).translate(a.x, a.y, a.z);
  };
  points.slice(1).forEach((to, i) => {
    const [a, b] = [new THREE.Vector3(...points[i]!), new THREE.Vector3(...to)];
    const n = Math.max(1, Math.round(a.distanceTo(b) / 1.4));
    for (let k = i ? 1 : 0; k <= n; k++) {
      const p = a.clone().lerp(b, k / n);
      parts.push(pipe(p, p.clone().setY(p.y + 1.07), 0.021));
    }
    for (const h of [1.07, 0.56]) parts.push(pipe(a.clone().setY(a.y + h), b.clone().setY(b.y + h), 0.021));
    const across = Math.abs(b.x - a.x) > Math.abs(b.z - a.z);
    parts.push(beam([a.x, a.y + 0.06, a.z], [b.x, b.y + 0.06, b.z], 0.1, "box", across ? 0 : 0).scale(1, 1, 1));
  });
  return join(parts);
}
/** Bar grating, bars along x. */
export function grating(x0: number, x1: number, z0: number, z1: number, y: number): G {
  const parts: G[] = [];
  const [w, d] = [x1 - x0, z1 - z0];
  for (let z = z0; z <= z1 + 1e-6; z += 0.034) parts.push(new THREE.BoxGeometry(w, 0.03, 0.005).translate(x0 + w / 2, y - 0.015, z));
  for (let x = x0; x <= x1 + 1e-6; x += 0.1) parts.push(new THREE.BoxGeometry(0.006, 0.006, d).translate(x, y - 0.002, z0 + d / 2));
  return join(parts);
}

/** Outline of a gear of `z` involute teeth at 20 degrees, for places that do not ask the physics program for one. */
export function involute(z: number, m: number) {
  const a = Math.PI / 9;
  const [rb, rt, rr] = [(m * z * Math.cos(a)) / 2, m * (z / 2 + 1), m * (z / 2 - 1.25)];
  const foot = Math.PI / 2 / z + Math.tan(a) - a;
  const last = Math.sqrt((rt / rb) ** 2 - 1);
  const first = rr > rb ? Math.sqrt((rr / rb) ** 2 - 1) : 0;
  const flank: [number, number][] = rr < rb ? [[rr, foot]] : [];
  for (let i = 0; i <= 4; i++) {
    const t = first + ((last - first) * i) / 4;
    flank.push([rb * Math.sqrt(1 + t * t), foot - (t - Math.atan(t))]);
  }
  const out: number[] = [];
  for (let k = 0; k < z; k++) {
    const mid = (k / z) * Math.PI * 2;
    for (const [r, b] of flank) out.push(r * Math.cos(mid - b), r * Math.sin(mid - b));
    for (const [r, b] of [...flank].reverse()) out.push(r * Math.cos(mid + b), r * Math.sin(mid + b));
  }
  return out;
}

/** Parts gathered by finish, each finish one mesh. */
export class Kit<Finish extends string> {
  private bins = new Map<Finish, G[]>();
  add(finish: Finish, ...parts: G[]) {
    const bin = this.bins.get(finish) ?? [];
    bin.push(...parts.map(plain));
    this.bins.set(finish, bin);
    return this;
  }
  /** The parts of each finish as one, for something that is built more than once. */
  whole(): [Finish, G][] {
    return [...this.bins].map(([finish, parts]) => [finish, mergeGeometries(parts)!]);
  }
  build(finishes: Record<Finish, THREE.Material>): THREE.Group {
    const group = new THREE.Group();
    for (const [finish, parts] of this.bins) {
      const mesh = new THREE.Mesh(mergeGeometries(parts)!, finishes[finish]);
      mesh.castShadow = mesh.receiveShadow = true;
      group.add(mesh);
      for (const p of parts) p.dispose();
    }
    this.bins.clear();
    return group;
  }
}
