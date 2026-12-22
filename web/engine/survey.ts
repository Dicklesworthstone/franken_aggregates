/**
 * Measures a heap of the motion program's stones the way a drone survey measures a real one: along upright
 * lines a few inches apart, from the ground to the top of the highest stone. That gives the space the heap
 * takes up, and the rock in it is what the lines pass through. Metres.
 */
import type { Family } from "../src/figures/_stone";

type Q = readonly [w: number, x: number, y: number, z: number];
type P3 = readonly [number, number, number];

export const times = (a: Q, b: Q): Q => [
  a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
  a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
  a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
  a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
];
/** The program turns a stone from its principal axes. `own` leads from those to the axes it is drawn in. */
export const drawn = (turn: Q, own: Q): Q => times(turn, [own[0], -own[1], -own[2], -own[3]]);
const spin = (q: Q, v: P3): P3 => {
  const [, x, y, z] = times(times(q, [0, ...v]), [q[0], -q[1], -q[2], -q[3]]);
  return [x, y, z];
};

/** Each side of a solid: the direction out of it, and how far it is from the middle. */
function sides(corners: ArrayLike<number>, rings: ArrayLike<number>) {
  const at = (i: number): P3 => [corners[3 * i]!, corners[3 * i + 1]!, corners[3 * i + 2]!];
  const out: { n: P3; far: number }[] = [];
  for (let i = 0; i < rings.length; i += rings[i]! + 1) {
    const [a, b, c] = [at(rings[i + 1]!), at(rings[i + 2]!), at(rings[i + 3]!)];
    const [ux, uy, uz, vx, vy, vz] = [b[0] - a[0], b[1] - a[1], b[2] - a[2], c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    const n: P3 = [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx];
    const far = n[0] * a[0] + n[1] * a[1] + n[2] * a[2];
    const long = Math.hypot(...n) * Math.sign(far);
    out.push({ n: [n[0] / long, n[1] / long, n[2] / long], far: far / long });
  }
  return out;
}

/** Tells one set of stone shapes from another. A recording holds only the number of each stone's shape. */
export const shapesOf = (family: Family) => new Bun.CryptoHasher("sha256").update(JSON.stringify([family.corners, family.rings])).digest("hex").slice(0, 16);

export interface Stone { shape: number; size: number; at: P3; turn: Q }
export interface Found {
  /** Under the top of the heap, m³, hollows and all. */
  space: number;
  /** Of that, rock. */
  rock: number;
  /** Of that, claimed by two stones at once. */
  twice: number;
}
/** Goes over `stones` from x0 to x1 and z0 to z1. `ground` is the height the heap stands on at x, or nothing where it doesn't reach. */
export function survey(family: Family, stones: readonly Stone[], [x0, x1, z0, z1]: readonly [number, number, number, number], ground: (x: number) => number | undefined, apart = 0.05): Found {
  const shapes = family.corners.map((c, i) => sides(c, family.rings[i]!));
  const placed = stones.map((s) => ({ ...s, faces: shapes[s.shape]!.map(({ n, far }) => ({ n: spin(s.turn, n), far: far * s.size })) }));
  const found: Found = { space: 0, rock: 0, twice: 0 };
  const [across, along] = [Math.round((x1 - x0) / apart), Math.round((z1 - z0) / apart)];
  const cell = ((x1 - x0) / across) * ((z1 - z0) / along);
  for (let i = 0; i < across; i++) {
    const x = x0 + ((i + 0.5) / across) * (x1 - x0);
    const floor = ground(x);
    if (floor === undefined) continue;
    const near = placed.filter((s) => Math.abs(s.at[0] - x) < s.size * 1.3);
    for (let j = 0; j < along; j++) {
      const z = z0 + ((j + 0.5) / along) * (z1 - z0);
      // Where the line goes into each stone and where it comes out.
      const cuts: [number, number][] = [];
      for (const s of near) {
        if (Math.abs(s.at[2] - z) > s.size * 1.3) continue;
        let [low, high] = [-Infinity, Infinity];
        for (const { n, far } of s.faces) {
          const left = far - n[0] * (x - s.at[0]) - n[2] * (z - s.at[2]);
          if (Math.abs(n[1]) < 1e-9) {
            if (left < 0) low = Infinity;
          } else if (n[1] > 0) high = Math.min(high, left / n[1]);
          else low = Math.max(low, left / n[1]);
        }
        if (high > low && s.at[1] + high > floor) cuts.push([Math.max(floor, s.at[1] + low), s.at[1] + high]);
      }
      cuts.sort((a, b) => a[0] - b[0]);
      let up = floor;
      for (const [a, b] of cuts) {
        found.rock += Math.max(0, b - Math.max(a, up)) * cell;
        found.twice += Math.max(0, Math.min(b, up) - a) * cell;
        up = Math.max(up, b);
      }
      found.space += (up - floor) * cell;
    }
  }
  return found;
}
