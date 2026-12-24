/** Outlines of land that never cross themselves, also when their rim is drawn in for a chamfer, and the blocks cut to them. */
import * as THREE from "three";

export type Point = [number, number];

export const area = (ring: Point[]) =>
  ring.reduce((sum, [x, y], i) => {
    const [u, v] = ring[(i + 1) % ring.length]!;
    return sum + x * v - u * y;
  }, 0) / 2;
const side = (a: Point, b: Point, c: Point) => (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);

/** Every two edges that cross or touch, except neighbours. An edge is named by the point it starts at. */
export function crossings(ring: Point[]): Point[] {
  const found: Point[] = [];
  const n = ring.length;
  for (let i = 0; i < n - 2; i++) {
    const [a, b] = [ring[i]!, ring[i + 1]!];
    const [west, east] = [Math.min(a[0], b[0]), Math.max(a[0], b[0])];
    const [north, south] = [Math.min(a[1], b[1]), Math.max(a[1], b[1])];
    for (let j = i + 2; j < (i ? n : n - 1); j++) {
      const [c, d] = [ring[j]!, ring[j + 1 === n ? 0 : j + 1]!];
      if ((c[0] < west && d[0] < west) || (c[0] > east && d[0] > east) || (c[1] < north && d[1] < north) || (c[1] > south && d[1] > south)) continue;
      if (side(a, b, c) * side(a, b, d) <= 0 && side(c, d, a) * side(c, d, b) <= 0) found.push([i, j]);
    }
  }
  return found;
}

/**
 * The ring through the same points without crossings. Thinning can carry the two shores of a narrow inlet past each
 * other; the points between them then run the other way round, which opens the inlet again. Each turn makes the ring
 * shorter, so this ends.
 */
export function uncross(ring: Point[]): Point[] {
  for (let left = ring.length; left; left--) {
    const [pair] = crossings(ring);
    if (!pair) return ring;
    const [i, j] = pair;
    ring = [...ring.slice(0, i + 1), ...ring.slice(i + 1, j + 1).reverse(), ...ring.slice(j + 1)];
  }
  throw Error("An outline still crosses itself");
}

/**
 * The ring drawn in by each distance of `by`, corner for corner. Where the land is too narrow for that, such as on a
 * spit, a corner moves less, down to not at all, because the two shores would pass each other and the block that
 * stands on them would turn inside out.
 */
export function inset(given: Point[], by: number[]): Point[][] {
  const ring = area(given) < 0 ? [...given].reverse() : given;
  const n = ring.length;
  const next = (i: number) => (i + 1) % n;
  const along = ring.map(([x, y], i): Point => {
    const [u, v] = ring[next(i)]!;
    const long = Math.hypot(u - x, v - y) || 1;
    return [(u - x) / long, (v - y) / long];
  });
  // Both edges at a corner move by the same distance. A sharp corner stops at 1.4 times that.
  const lean = ring.map((_, i): Point => {
    const [a, b] = [along[(i || n) - 1]!, along[i]!];
    const [x, y] = [-a[1] - b[1], a[0] + b[0]];
    const square = x * x + y * y;
    const k = square > 2 ? 2 / square : Math.sqrt(2 / Math.max(square, 1e-9));
    return [x * k, y * k];
  });
  const room = ring.map(() => 1);
  for (let pass = 0; ; pass++) {
    const rings = by.map((d) => ring.map(([x, y], i): Point => [x + lean[i]![0] * room[i]! * d, y + lean[i]![1] * room[i]! * d]));
    const tight = new Set<number>();
    for (const r of rings) {
      r.forEach(([x, y], i) => {
        const [u, v] = r[next(i)]!;
        if ((u - x) * along[i]![0] + (v - y) * along[i]![1] <= 0) tight.add(i).add(next(i));
      });
      for (const pair of crossings(r)) for (const i of pair) tight.add(i).add(next(i));
    }
    if (!tight.size || pass > 40) return rings;
    for (const i of tight) room[i] = pass < 6 ? room[i]! / 2 : 0;
  }
}

/**
 * The corners of the triangles that fill a ring. Three's own filling can cover water as well as land when it starts at
 * an unlucky corner, as it does at Maryland's first one; it then starts again at the next.
 */
function filled(ring: Point[]): Point[] {
  for (let k = 0; k < ring.length; k++) {
    const turned = [...ring.slice(k), ...ring.slice(0, k)];
    const faces = THREE.ShapeUtils.triangulateShape(turned.map(([x, y]) => new THREE.Vector2(x, y)), []).map((face) => face.map((i) => turned[i]!));
    if (Math.abs(faces.reduce((sum, face) => sum + Math.abs(area(face)), 0) - area(ring)) < 0.01) return faces.flat();
  }
  throw Error("An outline can't be filled");
}

/** The rings of an outline as the page carries it: M, points with L between them, Z. */
export const ringsOf = (path: string) => path.split("Z").filter(Boolean).map((ring) => ring.slice(1).split("L").map((p) => p.split(" ").map(Number) as Point));

/**
 * Land as a block, laid down with its lid at height `top` and its walls down to `foot`. `rim` leads from the walls to
 * the lid: how far in, and how far below the lid. The lid comes first, as group 0, then rim and walls as group 1. There
 * is no underside, which nobody sees.
 */
export function block(rings: Point[][], top: number, foot: number, rim: readonly (readonly [far: number, below: number])[]) {
  const [lid, sides]: [number[], number[]] = [[], []];
  for (const ring of rings) {
    const drawn = inset(ring, rim.map(([far]) => far));
    // The drawing has y down, so its corners run the other way round when it lies flat.
    for (const [x, z] of filled(drawn.at(-1)!).reverse()) lid.push(x, top, z);
    const levels = [[drawn[0]!, foot] as const, ...drawn.map((r, i) => [r, top - rim[i]![1]] as const)];
    for (let k = 1; k < levels.length; k++) {
      const [[under, low], [over, high]] = [levels[k - 1]!, levels[k]!];
      under.forEach(([x, z], i) => {
        const j = (i + 1) % under.length;
        const [[u, w], [a, c], [d, e]] = [under[j]!, over[i]!, over[j]!];
        sides.push(x, low, z, a, high, c, u, low, w, a, high, c, d, high, e, u, low, w);
      });
    }
  }
  const g = new THREE.BufferGeometry().setAttribute("position", new THREE.Float32BufferAttribute([...lid, ...sides], 3));
  g.addGroup(0, lid.length / 3, 0);
  g.addGroup(lid.length / 3, sides.length / 3, 1);
  g.computeVertexNormals();
  return g;
}
