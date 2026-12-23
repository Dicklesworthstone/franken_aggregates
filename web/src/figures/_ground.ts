/**
 * The pit: blasted rock faces, benches, the floor, and stockpiles of real stones. Metres, y up.
 *
 * A face is split along two sets of upright joints and one of flat ones, so it steps in blocks, and
 * keeps the half-round traces of the holes that were drilled to bring it down. A pile stands at 37
 * degrees, crushed stone's angle of repose, with its largest pieces at the foot, where they roll.
 */
import * as THREE from "three";
import { breathe, rng } from "./lib";
import { clad, type Bakery } from "./_matter";
import { family, skin, stone } from "./_stone";

type P2 = readonly [number, number];
const { PI } = Math;

/** Value noise in two directions, steady for a seed. */
export function field(seed: number) {
  const r = rng(seed);
  const grid = Float32Array.from({ length: 4096 }, r);
  const at = (x: number, y: number) => grid[(x & 63) | ((y & 63) << 6)]!;
  const smooth = (x: number, y: number) => {
    const [i, j] = [Math.floor(x), Math.floor(y)];
    let [u, v] = [x - i, y - j];
    u = u * u * (3 - 2 * u);
    v = v * v * (3 - 2 * v);
    return at(i, j) * (1 - u) * (1 - v) + at(i + 1, j) * u * (1 - v) + at(i, j + 1) * (1 - u) * v + at(i + 1, j + 1) * u * v;
  };
  return {
    at,
    noise: smooth,
    fbm: (x: number, y: number, octaves = 4) => {
      let [sum, size, total] = [0, 0.5, 0];
      for (let o = 0; o < octaves; o++) {
        sum += size * smooth(x + o * 17.3, y + o * 9.1);
        total += size;
        size /= 2;
        x *= 2.03;
        y *= 2.03;
      }
      return sum / total;
    },
  };
}

export interface Face {
  /** Foot of the wall seen from above; the pit is on the right of the way it runs. */
  path: readonly P2[];
  foot: number;
  high: number;
  seed: number;
  /** Distance between vertices. */
  step?: number;
  /** Width of the level ground on top, and whether soil lies on it. */
  shelf?: number;
  soil?: boolean;
}
const TONES = { rock: ["#8f8a80", "#a49b8c", "#77736c"], rust: "#7d5a40", soil: "#6d5138", pale: "#c9c2b4" };
/** One bench: the rock face, the shelf above it, and the drill traces left in it. */
export async function face(bake: Bakery, f: Face): Promise<THREE.Group> {
  const { step = 0.3, shelf = 6, high, foot } = f;
  const n = field(f.seed);
  // Points along the foot, evenly spaced, with the direction out of the rock at each.
  const line = new THREE.CatmullRomCurve3(f.path.map(([x, z]) => new THREE.Vector3(x, 0, z)), false, "centripetal");
  const long = line.getLength();
  const cols = Math.round(long / step);
  const rows = Math.round(high / step);
  const spine = line.getSpacedPoints(cols);
  const out = spine.map((_, i) => {
    const d = spine[Math.min(cols, i + 1)]!.clone().sub(spine[Math.max(0, i - 1)]!).normalize();
    return new THREE.Vector3(-d.z, 0, d.x);
  });
  // Facets between joints, at three sizes. The joints lean, as they do in granite: each facet is the
  // ground nearest one of a scatter of points, measured along the two joint directions, and is a
  // plane of its own.
  const facet = (u: number, v: number, wide: number, tall: number, layer: number) => {
    const [x, y] = [(u + v * 0.34) / wide, (v - u * 0.16) / tall];
    const [i, j] = [Math.floor(x), Math.floor(y)];
    let [best, next, dx, dy, ci, cj] = [9, 9, 0, 0, 0, 0];
    for (let p = -1; p <= 1; p++) {
      for (let q = -1; q <= 1; q++) {
        const [a, b] = [i + p + n.at(i + p + layer, j + q), j + q + n.at(i + p, j + q + layer)];
        const far = Math.max(Math.abs(x - a) + 0.35 * Math.abs(y - b), Math.abs(y - b) * 0.85);
        if (far < best) [next, best, dx, dy, ci, cj] = [best, far, x - a, y - b, i + p, j + q];
        else if (far < next) next = far;
      }
    }
    const [px, py] = [(n.at(ci + 13, cj + layer) - 0.5) * 0.95, (n.at(ci + layer, cj + 29) - 0.62) * 0.95];
    const depth = (du: number, dv: number) => n.at(ci + layer * 3, cj + 7) + px * (dx + (du + dv * 0.34) / wide) + py * (dy + (dv - du * 0.16) / tall);
    // `gap` runs down to nothing at the joint with the next facet.
    return { depth, tone: n.at(ci + 41, cj + layer), key: ci * 1009 + cj, gap: next - best };
  };
  const set = (u: number, v: number) => {
    const warp = (n.fbm(u * 0.35, v * 0.35, 2) - 0.5) * 0.9;
    const [a, b, d] = [facet(u + warp, v, 5.2, 7.5, 3), facet(u + warp, v + warp, 1.9, 2.7, 17), facet(u, v, 0.8, 0.9, 31)];
    const depth = (du: number, dv: number) => a.depth(du, dv) * 1.9 + b.depth(du, dv) * 0.85 + d.depth(du, dv) * 0.2;
    return { depth, tone: a.tone * 0.25 + b.tone * 0.5 + d.tone * 0.25, a, b, main: false, off: undefined as P2 | undefined, high: undefined as typeof depth | undefined };
  };
  const at: number[] = [];
  const colour: number[] = [];
  const [rock0, rock1, rock2, rust, soil, pale] = [...TONES.rock, TONES.rust, TONES.soil, TONES.pale].map((c) => new THREE.Color(c)) as THREE.Color[];
  const c = new THREE.Color();
  const down = Array.from({ length: rows + 1 }, (_, j) => j);
  const sets: ReturnType<typeof set>[][] = [];
  for (let i = 0; i <= cols; i++) {
    sets.push(down.map((j) => set(i * step, j * step)));
    await breathe();
  }
  // A joint runs between two vertices wherever they lie on different facets. The nearer one is moved
  // onto it, so that joints are lines and not steps of the mesh, and takes the facet that stands out.
  const seam = (i: number, j: number, k: number, l: number) => {
    const [p, q] = [sets[i]![j]!, sets[k]![l]!];
    const name = p.a.key !== q.a.key ? "a" : p.b.key !== q.b.key ? "b" : undefined;
    if (!name) return;
    const t = p[name].gap / Math.max(1e-6, p[name].gap + q[name].gap);
    const [near, far, by] = t <= 0.5 ? [p, q, t] : [q, p, t - 1];
    const off: P2 = [(k - i) * by * step, (l - j) * by * step];
    // The deeper joints come first.
    if (near.off && (near.main !== (name === "a") ? near.main : Math.hypot(...near.off) <= Math.hypot(...off))) return;
    [near.off, near.main] = [off, name === "a"];
    const from: P2 = t <= 0.5 ? [(i - k) * step, (j - l) * step] : [(k - i) * step, (l - j) * step];
    near.high = (du, dv) => Math.max(near.depth(du, dv), far.depth(du + from[0], dv + from[1]));
  };
  for (let i = 0; i <= cols; i++) {
    for (let j = 0; j <= rows; j++) {
      if (i < cols) seam(i, j, i + 1, j);
      if (j < rows) seam(i, j, i, j + 1);
    }
    await breathe();
  }
  const point = (i: number, j: number) => {
    const s = sets[i]![j]!;
    // The foot, the crest and the two ends stay where they are.
    const [du, dv] = [i > 0 && i < cols ? (s.off?.[0] ?? 0) : 0, j > 0 && j < rows ? (s.off?.[1] ?? 0) : 0];
    const [u, v] = [i * step + du, j * step + dv];
    const t = v / high;
    // Broad bays and buttresses, a batter of twelve degrees, and a ragged crest.
    const bay = (n.fbm(u * 0.045, 7, 3) - 0.5) * 5;
    const fine = (n.fbm(u * 1.4, v * 1.4, 3) - 0.5) * 0.24;
    const d = bay + (s.high ?? s.depth)(du, dv) + fine - v * 0.2 - Math.max(0, t - 0.9) * 6 * n.noise(u * 0.4, 60);
    const [p, o, along] = [spine[i]!, out[i]!, (du * long) / (cols * step)];
    const top = high + (n.fbm(u * 0.12, 90, 3) - 0.5) * 1.1;
    return [p.x + o.x * d + o.z * along, foot + t * top, p.z + o.z * d - o.x * along] as const;
  };
  const tint = (i: number, j: number) => {
    const [u, v] = [i * step, j * step];
    const s = sets[i]![j]!;
    c.copy(rock0!).lerp(s.tone > 0.5 ? rock1! : rock2!, Math.abs(s.tone - 0.5) * 1.8);
    // Water carries iron down from the joints; fresh breaks are pale.
    const drip = n.fbm(u * 0.55 + 5, v * 0.14, 4) * (0.45 + 0.75 * n.noise(u * 0.11, 21));
    c.lerp(rust!, Math.min(0.75, Math.max(0, drip - 0.34) * 3.4 * (0.3 + v / high)));
    if (n.at(s.b.key & 63, 50) > 0.86) c.lerp(pale!, 0.5);
    if (f.soil) c.lerp(soil!, Math.min(1, Math.max(0, (v / high - 0.84 + (n.fbm(u * 0.25, 77, 3) - 0.5) * 0.22) * 9)));
    return [c.r, c.g, c.b] as const;
  };
  const grid: ReturnType<typeof point>[][] = [];
  const tints: ReturnType<typeof tint>[][] = [];
  for (let i = 0; i <= cols; i++) {
    grid.push(down.map((j) => point(i, j)));
    tints.push(down.map((j) => tint(i, j)));
    await breathe();
  }
  for (let i = 0; i < cols; i++) {
    await breathe();
    for (let j = 0; j < rows; j++) {
      const ring = [[i, j], [i + 1, j], [i + 1, j + 1], [i, j + 1]] as const;
      const on = ring.map(([k, l]) => sets[k]![l]!.off !== undefined);
      // Cut the square along a joint that crosses it.
      const flip = on[0] && on[2] ? !(on[1] && on[3]) || (i * 7 + j * 13) % 2 === 1 : on[1] && on[3] ? false : (i * 7 + j * 13) % 2 === 1;
      for (const tri of flip ? [[0, 1, 2], [0, 2, 3]] : [[0, 1, 3], [1, 2, 3]]) {
        // A vertex on a joint belongs to two facets, so the colour comes from one that isn't.
        const [k, l] = ring[tri.find((m) => !on[m]) ?? tri[0]!]!;
        for (const m of tri) {
          at.push(...grid[ring[m]![0]]![ring[m]![1]]!);
          colour.push(...tints[k]![l]!);
        }
      }
    }
    // The shelf, which rises and falls a little.
    const [a, b] = [grid[i]![rows]!, grid[i + 1]![rows]!];
    const back = (p: readonly number[], k: number) => {
      const h = (n.fbm((k * step) / 5, 33, 3) - 0.5) * (f.soil ? 2.4 : 0.6);
      return [p[0]! - out[k]!.x * shelf, p[1]! + h, p[2]! - out[k]!.z * shelf] as const;
    };
    const [d, e] = [back(b, i + 1), back(a, i)];
    at.push(...a, ...b, ...d, ...a, ...d, ...e);
    const t = f.soil ? soil! : rock1!;
    for (let k = 0; k < 6; k++) colour.push(t.r, t.g, t.b);
  }
  await breathe();
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
  g.setAttribute("color", new THREE.Float32BufferAttribute(colour, 3));
  g.computeVertexNormals();
  await breathe();
  const group = new THREE.Group();
  const rock = new THREE.Mesh(g, clad(bake.get("stone"), { tiles: 0.42, vertexColors: true, dust: 0.55, dustColour: "#a99a83", side: THREE.DoubleSide }));
  rock.castShadow = rock.receiveShadow = true;
  group.add(rock);
  // Half-barrels of the last row of holes, 4.2 m apart, wherever the rock broke clean along them.
  const traces: THREE.Matrix4[] = [];
  const lots = rng(f.seed + 3);
  for (let u = 2; u < long - 2; u += 4.2) {
    const i = Math.round(u / step);
    let [from, to] = [0.1 + lots() * 0.4, 0];
    to = Math.min(0.94, from + 0.15 + lots() * 0.5);
    const [p, q] = [grid[i]![Math.floor(from * rows)]!, grid[i]![Math.floor(to * rows)]!];
    const [a, b] = [new THREE.Vector3(...p), new THREE.Vector3(...q)];
    const m = new THREE.Matrix4().makeRotationFromQuaternion(new THREE.Quaternion().setFromUnitVectors(new THREE.Vector3(0, 1, 0), b.clone().sub(a).normalize()));
    m.scale(new THREE.Vector3(1, a.distanceTo(b), 1)).setPosition(a.add(b).multiplyScalar(0.5).addScaledVector(out[i]!, 0.03));
    traces.push(m);
  }
  const barrels = new THREE.InstancedMesh(new THREE.CylinderGeometry(0.07, 0.07, 1, 10), clad(bake.get("stone"), { tiles: 1, color: "#aaa398" }), traces.length);
  traces.forEach((m, i) => barrels.setMatrixAt(i, m));
  barrels.receiveShadow = true;
  group.add(barrels);
  return group;
}

/** The pit floor: rolled stone and dust, with ruts where `ruts` run, falling away to the edges. */
export async function floor(bake: Bakery, wide: number, deep: number, options: { seed?: number; rise?: (x: number, z: number) => number; tint?: string; grid?: number } = {}) {
  const { seed = 5, rise = () => 0, tint = "#b7a98f", grid = 90 } = options;
  const n = field(seed);
  const g = new THREE.PlaneGeometry(wide, deep, grid, Math.round((grid * deep) / wide)).rotateX(-PI / 2);
  const p = g.getAttribute("position") as THREE.BufferAttribute;
  const colour = new Float32Array(p.count * 3);
  const [dry, wet] = [new THREE.Color("#ffffff"), new THREE.Color("#9c8f7c")];
  const c = new THREE.Color();
  for (let i = 0; i < p.count; i++) {
    if (i % 256 === 0) await breathe();
    const [x, z] = [p.getX(i), p.getZ(i)];
    p.setY(i, (n.fbm(x * 0.08 + 40, z * 0.08 + 40, 3) - 0.5) * 0.22 + rise(x, z));
    c.copy(dry).lerp(wet, Math.max(0, n.fbm(x * 0.05 + 9, z * 0.05 + 9, 4) - 0.42) * 2.6).toArray(colour, i * 3);
  }
  g.setAttribute("color", new THREE.BufferAttribute(colour, 3));
  await breathe();
  g.computeVertexNormals();
  const mesh = new THREE.Mesh(g, clad(bake.get("floor"), { tiles: 0.16, vertexColors: true, color: tint }));
  mesh.receiveShadow = true;
  return mesh;
}

export const REPOSE = (37 * PI) / 180;
export interface Heap {
  group: THREE.Group;
  /** Sets the radius of the foot, m. */
  size(radius: number): void;
  /** Height of the peak, m. */
  readonly top: number;
  /** Height of the slope over a place, m, or 0 beyond the foot. */
  height(x: number, z: number): number;
}
let chips: THREE.BufferGeometry[] | undefined;
/** Eight broken stones of unit volume, for anything that is strewn. */
export const strewn = () => (chips ??= Array.from({ length: 8 }, (_, i) => skin(stone(300 + i * 11, 0.35, 11))));

/**
 * A stockpile: a cone with a skin of separate stones. `grain` is the edge of an average stone, m;
 * sand has none that can be told apart.
 */
export function heap(bake: Bakery, o: { grain: number; stones: number; colour: string; seed: number; sand?: boolean }): Heap {
  const n = field(o.seed);
  const group = new THREE.Group();
  const [rings, sides] = [44, 132];
  const g = new THREE.BufferGeometry();
  const unit = new Float32Array((rings + 1) * (sides + 1) * 3);
  const index: number[] = [];
  // In units of the radius: x and z, and y as a share of the height.
  const reach = (a: number) => 1 + (n.fbm(Math.cos(a) * 1.4 + 9, Math.sin(a) * 1.4 + 9, 3) - 0.5) * 0.16;
  const profile = (t: number) => {
    // Straight sides, a crown a stone or two across and a foot that runs out.
    const body = 1 - Math.sqrt(t * t + 0.0016);
    return Math.max(0, body + Math.max(0, t - 0.9) ** 2 * 1.6);
  };
  const gully = (c: number, s: number, t: number) => (n.fbm(c * 5 + 30, s * 5 + t * 1.4 + 30, 3) - 0.5) * 0.045 * Math.sin(Math.min(1, t * 1.2) * PI);
  for (let r = 0; r <= rings; r++) {
    for (let s = 0; s <= sides; s++) {
      const a = ((s % sides) / sides) * PI * 2;
      const t = (r / rings) ** 1.05;
      const k = t * reach(a);
      unit.set([Math.cos(a) * k, r === rings ? -0.02 : profile(t) + gully(Math.cos(a), Math.sin(a), t), Math.sin(a) * k], (r * (sides + 1) + s) * 3);
      if (r < rings && s < sides) {
        const i = r * (sides + 1) + s;
        index.push(i, i + 1, i + sides + 1, i + sides + 1, i + 1, i + sides + 2);
      }
    }
  }
  const at = new THREE.BufferAttribute(new Float32Array(unit.length), 3);
  g.setAttribute("position", at);
  g.setIndex(index);
  const body = new THREE.Mesh(g, clad(bake.get(o.sand ? "sand" : "gravel"), { color: o.colour, tiles: o.sand ? 0.7 : Math.min(1.6, 0.045 / o.grain) }));
  body.castShadow = body.receiveShadow = true;
  body.frustumCulled = false;
  group.add(body);

  const lots = rng(o.seed + 11);
  const shapes = strewn();
  const each = Math.ceil(o.stones / shapes.length);
  const seeds: { a: number; t: number; size: number; turn: THREE.Quaternion }[] = [];
  const meshes = o.stones
    ? shapes.map((shape) => {
        const m = new THREE.InstancedMesh(shape, clad(bake.get("stone", 512), { color: o.colour, tiles: 1.2, fixed: false, dust: 0.25 }), each);
        const c = new THREE.Color();
        for (let i = 0; i < each; i++) {
          const t = Math.sqrt(lots()) * 1.05;
          // Large stones run to the foot.
          const size = o.grain * (0.55 + lots() * 0.75) * (0.75 + t * t * 0.75);
          seeds.push({ a: lots() * PI * 2, t, size, turn: new THREE.Quaternion(lots() - 0.5, lots() - 0.5, lots() - 0.5, lots() - 0.5).normalize() });
          m.setColorAt(i, c.setScalar(0.72 + lots() * 0.5));
        }
        m.castShadow = m.receiveShadow = true;
        m.frustumCulled = false;
        group.add(m);
        return m;
      })
    : [];
  const [p, s, m4] = [new THREE.Vector3(), new THREE.Vector3(), new THREE.Matrix4()];
  let top = 0;
  let foot = 1;
  return {
    group,
    get top() {
      return top;
    },
    height(x, z) {
      const r = Math.hypot(x, z);
      if (r < 1e-6) return profile(0) * top;
      const t = r / (reach(Math.atan2(z, x)) * foot);
      return t >= 1 ? 0 : Math.max(0, profile(t) + gully(x / r, z / r, t)) * top;
    },
    size(radius) {
      foot = radius;
      top = radius * Math.tan(REPOSE);
      const list = at.array as Float32Array;
      for (let i = 0; i < unit.length; i += 3) {
        list[i] = unit[i]! * radius;
        list[i + 1] = unit[i + 1]! * top;
        list[i + 2] = unit[i + 2]! * radius;
      }
      at.needsUpdate = true;
      g.computeVertexNormals();
      meshes.forEach((mesh, k) => {
        for (let i = 0; i < each; i++) {
          const d = seeds[k * each + i]!;
          const r = d.t * reach(d.a) * radius;
          p.set(Math.cos(d.a) * r, Math.max(0, profile(Math.min(1, d.t)) * top) + d.size * 0.12, Math.sin(d.a) * r);
          mesh.setMatrixAt(i, m4.compose(p, d.turn, s.setScalar(d.size)));
        }
        mesh.instanceMatrix.needsUpdate = true;
      });
    },
  };
}

/** Loose stones on the ground, thinning out from where they fell. */
export function scatter(bake: Bakery, count: number, seed: number, spot: (r: () => number) => { x: number; y: number; z: number; size: number }, colour = "#a59b8b") {
  const lots = rng(seed);
  const group = new THREE.Group();
  const shapes = strewn();
  const each = Math.ceil(count / shapes.length);
  const [p, q, s, m] = [new THREE.Vector3(), new THREE.Quaternion(), new THREE.Vector3(), new THREE.Matrix4()];
  const c = new THREE.Color();
  for (const shape of shapes) {
    const mesh = new THREE.InstancedMesh(shape, clad(bake.get("stone", 512), { color: colour, tiles: 1, fixed: false, dust: 0.45 }), each);
    for (let i = 0; i < each; i++) {
      const o = spot(lots);
      q.set(lots() - 0.5, lots() - 0.5, lots() - 0.5, lots() - 0.5).normalize();
      mesh.setMatrixAt(i, m.compose(p.set(o.x, o.y + o.size * 0.22, o.z), q, s.setScalar(o.size)));
      mesh.setColorAt(i, c.setScalar(0.7 + lots() * 0.5));
    }
    mesh.castShadow = mesh.receiveShadow = true;
    group.add(mesh);
  }
  return group;
}
export { family };
