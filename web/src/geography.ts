/**
 * The states as drawable outlines: the us-atlas build of the Census Bureau's cartographic files, already
 * projected (Albers, 975 by 610, Alaska and Hawaii moved in) and thinned here to what the page can show.
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { feature, mesh } from "topojson-client";
import type { GeometryCollection, Topology } from "topojson-specification";
import { uncross } from "./figures/_outline";
import { STATES } from "./states";

const topology = JSON.parse(readFileSync(join(import.meta.dir, "../node_modules/us-atlas/states-albers-10m.json"), "utf8")) as Topology<{
  states: GeometryCollection<{ name: string }>;
}>;
type P = [number, number];

/** Douglas-Peucker on a decoded arc. Neighbours share arcs, so their borders still meet. */
function thin(points: P[], off: number): P[] {
  if (points.length < 3) return points;
  const [a, b] = [points[0]!, points.at(-1)!];
  const [dx, dy] = [b[0] - a[0], b[1] - a[1]];
  const long = Math.hypot(dx, dy);
  let [far, at] = [0, 0];
  for (let i = 1; i < points.length - 1; i++) {
    const [x, y] = [points[i]![0] - a[0], points[i]![1] - a[1]];
    const d = long ? Math.abs(x * dy - y * dx) / long : Math.hypot(x, y);
    if (d > far) [far, at] = [d, i];
  }
  return far <= off ? [a, b] : [...thin(points.slice(0, at + 1), off).slice(0, -1), ...thin(points.slice(at), off)];
}
const { scale, translate } = topology.transform!;
const arcs = topology.arcs.map((arc) => {
  let [x, y] = [0, 0];
  const points = arc.map((d): P => [(x += d[0]!) * scale[0] + translate[0], (y += d[1]!) * scale[1] + translate[1]]);
  return thin(points, 0.9);
});
const thinned = { ...topology, transform: undefined, arcs } as unknown as typeof topology;

const area = (ring: P[]) => Math.abs(ring.reduce((s, [x, y], i) => s + x * ring[(i + 1) % ring.length]![1] - ring[(i + 1) % ring.length]![0] * y, 0) / 2);
const centre = (ring: P[]): P => {
  let [sx, sy, a] = [0, 0, 0];
  ring.forEach(([x, y], i) => {
    const [u, v] = ring[(i + 1) % ring.length]!;
    const k = x * v - u * y;
    [sx, sy, a] = [sx + (x + u) * k, sy + (y + v) * k, a + k];
  });
  return [sx / (3 * a), sy / (3 * a)];
};
export interface Shape {
  code: string;
  /** Absolute coordinates, one M…Z to a ring; the 3D map reads them back from the page. */
  d: string;
  at: P;
}
/** Miles across one unit of the drawing: the Earth's radius over the projection's scale. Alaska is drawn at 0.35 of that. */
export const MILES = 3958.8 / 1300;
export const SHAPES: Shape[] = STATES.map(([code, name]) => {
  const found = topology.objects.states.geometries.find((g) => (g.properties as { name?: string } | undefined)?.name === name);
  if (!found) throw Error(`The atlas has no ${name}`);
  const { geometry } = feature(thinned, found as Parameters<typeof feature>[1]) as { geometry: { type: string; coordinates: any } };
  const polygons = (geometry.type === "Polygon" ? [geometry.coordinates] : geometry.coordinates) as P[][][] | P[][];
  const rings = (polygons as unknown as P[][][]).map((p) => p[0]!).sort((a, b) => area(b) - area(a));
  const kept = rings.filter((r, i) => i === 0 || area(r) > 8);
  const n = (v: number) => Math.round(v * 10) / 10;
  return {
    code,
    d: kept.map((r) => `M${uncross(r.slice(0, -1).map(([x, y]): P => [n(x), n(y)])).map((p) => p.join(" ")).join("L")}Z`).join(""),
    at: centre(rings[0]!).map((v) => Math.round(v)) as P,
  };
});

/** The lines between counties of the same state, thinned: x and y in turn, one list to a line. */
export function countyLines(): number[][] {
  const atlas = JSON.parse(readFileSync(join(import.meta.dir, "../node_modules/us-atlas/counties-albers-10m.json"), "utf8")) as Topology<{ counties: GeometryCollection<{ name: string }> }>;
  const lines = mesh(atlas, atlas.objects.counties as Parameters<typeof mesh>[1], (a, b) => a !== b && String(a.id).slice(0, 2) === String(b.id).slice(0, 2));
  return (lines.coordinates as P[][]).map((line) => thin(line, 0.3).flatMap(([x, y]) => [Math.round(x * 10) / 10, Math.round(y * 10) / 10]));
}
