/**
 * Crushed stone as solid geometry. A stone is a convex polyhedron cut from a block by flat fracture
 * planes, the way rock parts along its joints, and it can be cut again into pieces that fit back
 * together exactly. The physics gets these same solids, so what is drawn is what collides.
 */
import * as THREE from "three";
import { breathe, rng } from "./lib";

export type P3 = readonly [number, number, number];
/** Convex solid: each face is a ring of corners, counter-clockwise seen from outside. */
export type Solid = P3[][];

const sub = (a: P3, b: P3): P3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const dot = (a: P3, b: P3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: P3, b: P3): P3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (a: P3): P3 => {
  const l = Math.hypot(...a) || 1;
  return [a[0] / l, a[1] / l, a[2] / l];
};

export function block(x: number, y: number, z: number): Solid {
  const c = (i: number): P3 => [i & 1 ? x / 2 : -x / 2, i & 2 ? y / 2 : -y / 2, i & 4 ? z / 2 : -z / 2];
  return [[0, 4, 6, 2], [1, 3, 7, 5], [0, 1, 5, 4], [2, 6, 7, 3], [0, 2, 3, 1], [4, 5, 7, 6]].map((ring) => ring.map(c));
}

/** The part of a solid on the inner side of the plane `n·p = d`, closed with a new face. */
function keep(solid: Solid, n: P3, d: number): Solid {
  const out: Solid = [];
  const rim: P3[] = [];
  for (const ring of solid) {
    const cut: P3[] = [];
    ring.forEach((a, i) => {
      const b = ring[(i + 1) % ring.length]!;
      const [da, db] = [dot(n, a) - d, dot(n, b) - d];
      if (da <= 0) cut.push(a);
      if ((da < 0 && db > 0) || (da > 0 && db < 0)) {
        const t = da / (da - db);
        const p: P3 = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
        cut.push(p);
        rim.push(p);
      }
    });
    if (cut.length > 2) out.push(cut);
  }
  if (rim.length > 2) {
    const mid = rim.reduce<P3>((m, p) => [m[0] + p[0] / rim.length, m[1] + p[1] / rim.length, m[2] + p[2] / rim.length], [0, 0, 0]);
    const u = unit(sub(rim[0]!, mid));
    const v = cross(n, u);
    const turn = (p: P3) => Math.atan2(dot(sub(p, mid), v), dot(sub(p, mid), u));
    const ring = [...rim].sort((a, b) => turn(a) - turn(b)).filter((p, i, all) => Math.hypot(...sub(p, all[(i + 1) % all.length]!)) > 1e-7);
    if (ring.length > 2) out.push(ring);
  }
  return out;
}

/** Volume and centre of mass, summed over the tetrahedra under each face. */
export function weigh(solid: Solid) {
  let volume = 0;
  const m = [0, 0, 0];
  for (const ring of solid) {
    for (let i = 1; i + 1 < ring.length; i++) {
      const [a, b, c] = [ring[0]!, ring[i]!, ring[i + 1]!];
      const v = dot(a, cross(b, c)) / 6;
      volume += v;
      for (let k = 0; k < 3; k++) m[k]! += (v * (a[k]! + b[k]! + c[k]!)) / 4;
    }
  }
  return { volume, centre: [m[0]! / volume, m[1]! / volume, m[2]! / volume] as P3 };
}
export const shift = (solid: Solid, by: P3): Solid => solid.map((ring) => ring.map((p) => [p[0] + by[0], p[1] + by[1], p[2] + by[2]] as P3));
const scale = (solid: Solid, k: number): Solid => solid.map((ring) => ring.map((p) => [p[0] * k, p[1] * k, p[2] * k] as P3));

const direction = (random: () => number): P3 => {
  const z = random() * 2 - 1;
  const a = random() * Math.PI * 2;
  const r = Math.sqrt(1 - z * z);
  return [Math.cos(a) * r, Math.sin(a) * r, z];
};
/** A stone of unit volume, centred on its mass. `round` near 1 gives a cobble, near 0 a sharp shard. */
export function stone(seed: number, round = 0.45, cuts = 13): Solid {
  const random = rng(seed * 7919 + 13);
  let s = block(1.15 + random() * 0.5, 0.85 + random() * 0.35, 1 + random() * 0.4);
  for (let i = 0; i < cuts; i++) {
    const n = direction(random);
    // How far the stone reaches in this direction decides how deep a cut can go.
    const reach = Math.max(...s.flat().map((p) => dot(n, p)));
    s = keep(s, n, reach * (0.66 + round * 0.18 + random() * 0.22));
  }
  const { volume, centre } = weigh(s);
  return scale(shift(s, [-centre[0], -centre[1], -centre[2]]), 1 / Math.cbrt(volume));
}

/**
 * Breaks a stone along flat planes into pieces that hold the given shares of its volume. The pieces
 * keep their places in the parent and come back in the order of the shares.
 */
export function shatter(solid: Solid, seed: number, shares: readonly number[]): Solid[] {
  const random = rng(seed * 104729 + 7);
  const out: Solid[] = [];
  const halve = (part: Solid, want: readonly (readonly [number, number])[]) => {
    if (want.length < 2) {
      out[want[0]![0]] = part;
      return;
    }
    // Two groups as even as they come, so that the first crack runs through the middle.
    const sides: [number, number][][] = [[], []];
    const sum: [number, number] = [0, 0];
    for (const [i, share] of want) {
      const s = sum[0] <= sum[1] ? 0 : 1;
      sides[s]!.push([i, share]);
      sum[s] += share;
    }
    const { centre, volume } = weigh(part);
    const goal = (volume * sum[0]) / (sum[0] + sum[1]);
    const points = part.flat();
    const long = points.reduce((far, p) => (Math.hypot(...sub(p, centre)) > Math.hypot(...sub(far, centre)) ? p : far));
    const along = unit(sub(long, centre));
    const loose = direction(random);
    // Across the longest direction more often than not.
    const n = unit([along[0] + loose[0] * 0.75, along[1] + loose[1] * 0.75, along[2] + loose[2] * 0.75]);
    const reach = points.map((p) => dot(n, p));
    let [low, high] = [Math.min(...reach), Math.max(...reach)];
    for (let i = 0; i < 24; i++) {
      const mid = (low + high) / 2;
      const less = keep(part, n, mid);
      if (less.length > 3 && weigh(less).volume > goal) high = mid;
      else low = mid;
    }
    const d = (low + high) / 2;
    halve(keep(part, n, d), sides[0]!);
    halve(keep(part, [-n[0], -n[1], -n[2]], -d), sides[1]!);
  };
  halve(solid, shares.map((s, i) => [i, s] as const));
  return out;
}

/** Flat-shaded triangles. `chip` nudges long edges so that a large stone is not perfectly flat. */
export function skin(solid: Solid): THREE.BufferGeometry {
  const at: number[] = [];
  const normal: number[] = [];
  for (const ring of solid) {
    const n = unit(cross(sub(ring[1]!, ring[0]!), sub(ring[2]!, ring[0]!)));
    for (let i = 1; i + 1 < ring.length; i++) {
      for (const p of [ring[0]!, ring[i]!, ring[i + 1]!]) {
        at.push(...p);
        normal.push(...n);
      }
    }
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
  g.setAttribute("normal", new THREE.Float32BufferAttribute(normal, 3));
  return g;
}

/**
 * A stone for a close view: every face is subdivided, corners are knocked off and the skin is
 * roughened, so light breaks across it as it does on a fresh fracture.
 */
export function rough(solid: Solid, seed: number, steps = 3, depth = 0.035): THREE.BufferGeometry {
  const random = rng(seed + 401);
  const waves = Array.from({ length: 7 }, () => ({ n: direction(random), f: 3 + random() * 9, p: random() * 6.28, a: 0.4 + random() * 0.6 }));
  const size = Math.cbrt(weigh(solid).volume);
  const planes = solid.map((ring) => {
    const n = unit(cross(sub(ring[1]!, ring[0]!), sub(ring[2]!, ring[0]!)));
    return { n, d: dot(n, ring[0]!) };
  });
  // A point's distance inside each plane says how near it is to an edge or a corner.
  const soften = (p: P3): P3 => {
    let [x, y, z] = p;
    const gaps = planes.map((q) => q.d - dot(q.n, p)).sort((a, b) => a - b);
    const edge = Math.max(0, 1 - (gaps[1] ?? 1) / (0.09 * size)) * 0.022 * size + Math.max(0, 1 - (gaps[2] ?? 1) / (0.12 * size)) * 0.03 * size;
    const bump = waves.reduce((s, w) => s + Math.sin((dot(w.n, p) / size) * w.f + w.p) * w.a, 0) / waves.length;
    const r = Math.hypot(x, y, z) || 1;
    const k = (r - edge + bump * depth * size) / r;
    return [x * k, y * k, z * k];
  };
  const at: number[] = [];
  const split = (a: P3, b: P3, c: P3, left: number) => {
    if (!left) {
      at.push(...soften(a), ...soften(b), ...soften(c));
      return;
    }
    const half = (p: P3, q: P3): P3 => [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2, (p[2] + q[2]) / 2];
    const [ab, bc, ca] = [half(a, b), half(b, c), half(c, a)];
    split(a, ab, ca, left - 1);
    split(ab, b, bc, left - 1);
    split(ca, bc, c, left - 1);
    split(ab, bc, ca, left - 1);
  };
  for (const ring of solid) for (let i = 1; i + 1 < ring.length; i++) split(ring[0]!, ring[i]!, ring[i + 1]!, steps);
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
  g.computeVertexNormals();
  return g;
}

/** Corners, for the physics: xyz of every distinct vertex. */
export function corners(solid: Solid): P3[] {
  const seen: P3[] = [];
  for (const p of solid.flat()) if (!seen.some((q) => Math.hypot(...sub(p, q)) < 1e-5)) seen.push(p);
  return seen;
}

/** Stones and everything they can break into, as plain numbers that a worker can be sent. */
export interface Family {
  solids: Solid[];
  corners: number[][];
  rings: number[][];
  /** Parent, child, then the child's place in the parent: x, y, z, turn w, x, y, z, and size. */
  pieces: number[][];
  /** How many of the solids, from the first, are whole stones as they come from the shot. */
  whole: number;
  /** Share of each solid's mass that is fine rock, and not pieces, once it has broken. */
  fine: number[];
}
/** Adds a solid to a family and returns its number. */
function admit(out: Family, solid: Solid) {
  const points = corners(solid);
  const near = (p: P3) => points.findIndex((q) => Math.hypot(...sub(p, q)) < 1e-4);
  out.solids.push(solid);
  out.corners.push(points.flat());
  out.rings.push(
    solid.flatMap((ring) => {
      const at = ring.map(near).filter((k, i, all) => k >= 0 && k !== all[(i + 1) % all.length]);
      return at.length > 2 ? [at.length, ...at] : [];
    }),
  );
  return out.solids.length - 1;
}
/** A solid about its own centre at unit volume, with the place and size it had. */
function own(solid: Solid) {
  const { volume, centre } = weigh(solid);
  const size = Math.cbrt(volume);
  return { centre, size, unit: solid.map((ring) => ring.map((p): P3 => [(p[0] - centre[0]) / size, (p[1] - centre[1]) / size, (p[2] - centre[2]) / size])) };
}
/** Shares of a stone's volume that go to its pieces when it is crushed. What is left over is fine rock. */
export interface Split {
  pieces: readonly number[];
  /** Pieces no larger than this, against the edge of the whole stone they come from, don't split again. */
  least: number;
}
/** Without a split, whole stones that never break. */
export function family(seed: number, parents: number, split: Split = { pieces: [], least: Infinity }, round = 0.4): Family {
  const out: Family = { solids: [], corners: [], rings: [], pieces: [], whole: parents, fine: [] };
  const kept = split.pieces.reduce((a, b) => a + b, 0);
  const queue = Array.from({ length: parents }, (_, i) => ({ solid: admit(out, stone(seed + i * 17, round)), size: 1 }));
  for (const { solid, size } of queue) {
    out.fine[solid] = 0;
    if (size <= split.least) continue;
    out.fine[solid] = 1 - kept;
    const random = rng(seed * 31 + solid * 7);
    // The two halves are seldom equal.
    const lean = (random() - 0.5) * 0.3;
    const shares = split.pieces.map((s, i) => (i === 0 ? s * (1 + lean) : i === 1 ? s * (1 - lean) : s));
    for (const piece of shatter(out.solids[solid]!, seed * 131 + solid, shares)) {
      const { centre, size: edge, unit: shape } = own(piece);
      const child = admit(out, shape);
      // The rock crumbles along the cracks, so each piece is a little smaller than its place was.
      const less = edge * Math.cbrt(kept);
      out.pieces.push([solid, child, ...centre, 1, 0, 0, 0, less]);
      queue.push({ solid: child, size: size * less });
    }
  }
  return out;
}

/**
 * Breaks a block of ground into the pieces its joints and the shot leave: beds nearly level, two sets
 * of joints nearly upright, and small pieces where `crushed` is high, as it is beside a hole. The
 * pieces fit together exactly.
 */
export async function rubble(ground: Solid, into: number, seed: number, crushed: (at: P3) => number): Promise<Solid[]> {
  const random = rng(seed);
  const sets: P3[] = [unit([0.07, 1, 0.05]), unit([1, 0.1, 0.24]), unit([-0.2, 0.08, 1])];
  const pieces = [{ solid: ground, rank: 1 }];
  for (let guard = 0; pieces.length < into && guard < into * 4; guard++) {
    await breathe();
    // Among the largest few, so that sizes stay as mixed as they are in a real muck pile.
    const { solid, rank } = pieces.splice(Math.floor(random() ** 2 * Math.min(pieces.length, 9)), 1)[0]!;
    const { centre, volume } = weigh(solid);
    const points = solid.flat();
    const spans = sets.map((n) => {
      const reach = points.map((p) => dot(n, p));
      return Math.max(...reach) - Math.min(...reach);
    });
    const widest = spans.indexOf(Math.max(...spans));
    const loose = direction(random);
    const n = unit([sets[widest]![0] + loose[0] * 0.42, sets[widest]![1] + loose[1] * 0.42, sets[widest]![2] + loose[2] * 0.42]);
    const d = dot(n, centre) + (random() - 0.5) * 0.4 * spans[widest]!;
    const halves = [keep(solid, n, d), keep(solid, [-n[0], -n[1], -n[2]], -d)].filter((h) => h.length > 3);
    if (halves.length < 2 || Math.min(...halves.map((h) => weigh(h).volume)) < volume * 0.12) {
      pieces.push({ solid, rank: rank * 0.8 });
    } else {
      for (const h of halves) {
        const w = weigh(h);
        pieces.push({ solid: h, rank: w.volume * crushed(w.centre) });
      }
    }
    pieces.sort((a, b) => b.rank - a.rank);
  }
  return pieces.map((x) => x.solid);
}
/** The same solid gone to stones where it lies: about so many, large and small, each loose and turned its own way. */
export async function broken(solid: Solid, into: number, seed: number): Promise<Solid[]> {
  const random = rng(seed);
  // Some corners are crushed finer than others.
  const [fine, other] = [direction(random), direction(random)];
  const pieces = await rubble(solid, into, seed, (at) => 0.25 + 4 * Math.max(0, dot(fine, at), dot(other, at)) ** 2);
  return pieces.map((piece) => {
    const { centre: from } = weigh(piece);
    const [axis, a, away] = [direction(random), (random() - 0.5) * 1.3, 0.97 + random() * 0.17];
    const [c, s, k] = [Math.cos(a), Math.sin(a), 0.74 + random() * 0.2];
    return piece.map((ring) =>
      ring.map((p): P3 => {
        const q: P3 = [p[0] - from[0], p[1] - from[1], p[2] - from[2]];
        const [along, over] = [dot(axis, q) * (1 - c), [axis[1] * q[2] - axis[2] * q[1], axis[2] * q[0] - axis[0] * q[2], axis[0] * q[1] - axis[1] * q[0]]];
        return [0, 1, 2].map((i) => from[i]! * away + k * (q[i]! * c + over[i]! * s + axis[i]! * along)) as unknown as P3;
      }),
    );
  });
}
/** Planes a solid down to `d` along `n`, or leaves it alone if nothing would be left. */
export function trim(solid: Solid, n: P3, d: number): Solid {
  const u = unit(n);
  const less = keep(solid, u, d / Math.hypot(...n));
  return less.length > 3 && weigh(less).volume > weigh(solid).volume * 0.3 ? less : solid;
}
/** Solids where they lie, sorted out for the physics: each one's shape, place and size. */
export function sorted(solids: readonly Solid[]) {
  const family: Family = { solids: [], corners: [], rings: [], pieces: [], whole: solids.length, fine: solids.map(() => 0) };
  const [at, size]: [P3[], number[]] = [[], []];
  for (const solid of solids) {
    const o = own(solid);
    admit(family, o.unit);
    at.push(o.centre);
    size.push(o.size);
  }
  return { family, at, size };
}
